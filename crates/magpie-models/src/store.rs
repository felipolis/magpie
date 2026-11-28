use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::asset::{Asset, Packing};
use crate::error::{Error, Result};

/// Bytes read from the network and written to disk at a time.
const CHUNK_BYTES: usize = 64 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// A download carries this suffix until it is whole and checked.
const DOWNLOAD_SUFFIX: &str = "download";
/// A file being unpacked from a download carries this one until it is whole.
const PARTIAL_SUFFIX: &str = "part";

/// How far an installation has come, in bytes downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

/// The folder that holds the downloaded models and runtime. A file only
/// appears under its final name once its checksum matched, so a file that
/// exists is a verified one.
#[derive(Debug, Clone)]
pub struct ModelStore {
    root: PathBuf,
}

impl ModelStore {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Where an asset is kept, whether or not it is there yet.
    #[must_use]
    pub fn path(&self, asset: &Asset) -> PathBuf {
        self.root.join(asset.path)
    }

    #[must_use]
    pub fn has_all(&self, assets: &[Asset]) -> bool {
        assets.iter().all(|asset| self.path(asset).is_file())
    }

    /// Downloads every asset that is not there yet. Blocks until done, so it
    /// belongs on a background thread; `cancel` stops it between chunks.
    ///
    /// # Errors
    /// Fails when a download fails, does not match its checksum, or cannot
    /// be written. Assets installed before the failure are kept.
    pub fn install(
        &self,
        assets: &[Asset],
        progress: &mut dyn FnMut(Progress),
        cancel: &AtomicBool,
    ) -> Result<()> {
        let missing: Vec<&Asset> = assets
            .iter()
            .filter(|asset| !self.path(asset).is_file())
            .collect();
        let total = missing.iter().map(|asset| asset.size).sum();
        let mut done = 0;
        progress(Progress { done, total });
        if missing.is_empty() {
            return Ok(());
        }
        let client = client()?;
        for asset in missing {
            let response = client.get(asset.url).send()?;
            if !response.status().is_success() {
                return Err(Error::Status {
                    file: asset.path.to_owned(),
                    status: response.status().as_u16(),
                });
            }
            self.install_from(response, asset, cancel, &mut |bytes| {
                done += bytes;
                progress(Progress { done, total });
            })?;
        }
        Ok(())
    }

    /// Deletes the assets that `keep` does not also list: a model whose
    /// feature was turned off, but not the runtime another feature uses.
    ///
    /// # Errors
    /// Fails when a file exists but cannot be deleted.
    pub fn remove(&self, assets: &[Asset], keep: &[Asset]) -> Result<()> {
        for asset in assets.iter().filter(|asset| !keep.contains(asset)) {
            let path = self.path(asset);
            let removed = match path.parent() {
                Some(folder) if asset.packing.is_folder() => fs::remove_dir_all(folder),
                _ => fs::remove_file(&path),
            };
            match removed {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
        Ok(())
    }

    /// Writes a download to a partial file while hashing it, checks it, and
    /// only then gives the file (or the archive member) its final name.
    fn install_from(
        &self,
        mut download: impl Read,
        asset: &Asset,
        cancel: &AtomicBool,
        on_bytes: &mut dyn FnMut(u64),
    ) -> Result<()> {
        let target = self.path(asset);
        let folder = target.parent().unwrap_or(&self.root).to_owned();
        // A folder asset is downloaded beside its folder, which appears whole.
        let partial = if asset.packing.is_folder() {
            with_suffix(&folder, DOWNLOAD_SUFFIX)
        } else {
            with_suffix(&target, DOWNLOAD_SUFFIX)
        };
        if let Some(parent) = partial.parent() {
            fs::create_dir_all(parent)?;
        }
        let written = write_hashed(&mut download, &partial, cancel, on_bytes)
            .and_then(|(size, digest)| verify(asset, size, &digest));
        if let Err(error) = written {
            let _ = fs::remove_file(&partial);
            return Err(error);
        }
        let unpacked = match asset.packing {
            Packing::Plain => return Ok(fs::rename(&partial, &target)?),
            Packing::Zip { member } => unpack_zip(&partial, member, &target),
            Packing::ZipFolder => unpack_folder(&folder, &target, |unpacking| {
                let mut zip = zip::ZipArchive::new(BufReader::new(File::open(&partial)?))?;
                zip.extract(unpacking)?;
                Ok(unpacking.to_owned())
            }),
            Packing::TarGzFolder { root } => unpack_folder(&folder, &target, |unpacking| {
                let gz = flate2::read::GzDecoder::new(BufReader::new(File::open(&partial)?));
                tar::Archive::new(gz).unpack(unpacking)?;
                Ok(unpacking.join(root))
            }),
        };
        let _ = fs::remove_file(&partial);
        unpacked
    }
}

fn client() -> Result<reqwest::blocking::Client> {
    // Several parts of the app may install the provider; the first one wins.
    let _ = rustls::crypto::ring::default_provider().install_default();
    Ok(reqwest::blocking::Client::builder()
        .user_agent(concat!("Magpie/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT_TIMEOUT)
        // Models are large: the whole transfer has no time limit.
        .timeout(None)
        .build()?)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

fn write_hashed(
    download: &mut impl Read,
    path: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(u64, String)> {
    let mut file = File::create(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; CHUNK_BYTES];
    let mut size = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let read = match download.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        let chunk = &buffer[..read];
        hasher.update(chunk);
        file.write_all(chunk)?;
        let bytes = read as u64;
        size += bytes;
        on_bytes(bytes);
    }
    file.sync_all()?;
    Ok((size, hex::encode(hasher.finalize())))
}

fn verify(asset: &Asset, size: u64, digest: &str) -> Result<()> {
    if size != asset.size {
        return Err(Error::Size {
            file: asset.path.to_owned(),
            expected: asset.size,
            actual: size,
        });
    }
    if digest != asset.sha256 {
        return Err(Error::Checksum {
            file: asset.path.to_owned(),
        });
    }
    Ok(())
}

fn unpack_zip(archive: &Path, member: &str, target: &Path) -> Result<()> {
    let mut zip = zip::ZipArchive::new(BufReader::new(File::open(archive)?))?;
    let mut entry = zip.by_name(member).map_err(|error| match error {
        zip::result::ZipError::FileNotFound => Error::MissingMember {
            member: member.to_owned(),
        },
        error => error.into(),
    })?;
    write_atomically(&mut entry, target)
}

/// Unpacks an archive into a partial folder, then gives the folder its
/// final name, once the file that must be there is.
fn unpack_folder(
    folder: &Path,
    target: &Path,
    unpack: impl FnOnce(&Path) -> Result<PathBuf>,
) -> Result<()> {
    let unpacking = with_suffix(folder, PARTIAL_SUFFIX);
    let _ = fs::remove_dir_all(&unpacking);
    fs::create_dir_all(&unpacking)?;
    let result = unpack(&unpacking).and_then(|unpacked| {
        if !unpacked.join(file_name(target)).is_file() {
            return Err(Error::MissingMember {
                member: file_name(target).to_string_lossy().into_owned(),
            });
        }
        let _ = fs::remove_dir_all(folder);
        Ok(fs::rename(unpacked, folder)?)
    });
    let _ = fs::remove_dir_all(&unpacking);
    result
}

fn file_name(path: &Path) -> &std::ffi::OsStr {
    path.file_name().unwrap_or_default()
}

fn write_atomically(source: &mut impl Read, target: &Path) -> Result<()> {
    let partial = with_suffix(target, PARTIAL_SUFFIX);
    let copied = File::create(&partial).and_then(|mut file| {
        io::copy(source, &mut file)?;
        file.sync_all()
    });
    match copied {
        Ok(()) => Ok(fs::rename(&partial, target)?),
        Err(error) => {
            let _ = fs::remove_file(&partial);
            Err(error.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    const CONTENT: &[u8] = b"magpie model weights";

    fn sha256(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    /// An asset that points nowhere: the tests hand its download over directly.
    fn asset(download: &[u8], packing: Packing) -> Asset {
        Asset {
            path: "model/weights.onnx",
            url: "https://example.invalid/weights",
            sha256: Box::leak(sha256(download).into_boxed_str()),
            size: download.len() as u64,
            packing,
        }
    }

    fn install(store: &ModelStore, download: &[u8], asset: &Asset) -> Result<()> {
        store.install_from(
            Cursor::new(download),
            asset,
            &AtomicBool::new(false),
            &mut |_| {},
        )
    }

    fn zip_with(member: &str, content: &[u8]) -> Vec<u8> {
        let mut archive = Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut archive);
        zip.start_file(member, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content).unwrap();
        zip.finish().unwrap();
        archive.into_inner()
    }

    #[test]
    fn a_matching_download_is_installed() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(CONTENT, Packing::Plain);

        install(&store, CONTENT, &asset).unwrap();

        assert!(store.has_all(&[asset]));
        assert_eq!(fs::read(store.path(&asset)).unwrap(), CONTENT);
    }

    #[test]
    fn a_tampered_download_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(CONTENT, Packing::Plain);

        let error = install(&store, b"magpie model weightz", &asset).unwrap_err();

        assert!(matches!(error, Error::Checksum { .. }), "{error}");
        assert!(!store.has_all(&[asset]));
        assert!(!with_suffix(&store.path(&asset), DOWNLOAD_SUFFIX).exists());
    }

    #[test]
    fn a_short_download_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(CONTENT, Packing::Plain);

        let error = install(&store, &CONTENT[..4], &asset).unwrap_err();

        assert!(matches!(error, Error::Size { .. }), "{error}");
    }

    #[test]
    fn a_cancelled_download_stops() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(CONTENT, Packing::Plain);

        let error = store
            .install_from(
                Cursor::new(CONTENT),
                &asset,
                &AtomicBool::new(true),
                &mut |_| {},
            )
            .unwrap_err();

        assert!(matches!(error, Error::Cancelled));
        assert!(!store.has_all(&[asset]));
    }

    #[test]
    fn a_zip_member_is_unpacked() {
        let download = zip_with("lib/runtime.dll", CONTENT);
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(
            &download,
            Packing::Zip {
                member: "lib/runtime.dll",
            },
        );

        install(&store, &download, &asset).unwrap();

        assert_eq!(fs::read(store.path(&asset)).unwrap(), CONTENT);
        assert!(!with_suffix(&store.path(&asset), DOWNLOAD_SUFFIX).exists());
    }

    #[test]
    fn a_zip_folder_is_unpacked_whole() {
        let mut archive = Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut archive);
        for name in ["server.exe", "lib.dll"] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(CONTENT).unwrap();
        }
        zip.finish().unwrap();
        let download = archive.into_inner();
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = Asset {
            path: "server/b1/server.exe",
            ..asset(&download, Packing::ZipFolder)
        };

        install(&store, &download, &asset).unwrap();

        assert!(store.has_all(&[asset]));
        assert!(dir.path().join("server/b1/lib.dll").is_file());

        store.remove(&[asset], &[]).unwrap();
        assert!(!dir.path().join("server/b1").exists());
    }

    #[test]
    fn a_tar_gz_folder_is_unpacked_without_its_root() {
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        for name in ["build-1/server", "build-1/libllama.so"] {
            let mut header = tar::Header::new_gnu();
            header.set_size(CONTENT.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append_data(&mut header, name, CONTENT).unwrap();
        }
        let download = builder.into_inner().unwrap().finish().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = Asset {
            path: "server/b1/server",
            ..asset(&download, Packing::TarGzFolder { root: "build-1" })
        };

        install(&store, &download, &asset).unwrap();

        assert!(store.has_all(&[asset]));
        assert!(dir.path().join("server/b1/libllama.so").is_file());
    }

    #[test]
    fn a_folder_without_its_file_is_rejected() {
        let mut archive = Cursor::new(Vec::new());
        zip::ZipWriter::new(&mut archive).finish().unwrap();
        let download = archive.into_inner();
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = Asset {
            path: "server/b1/server.exe",
            ..asset(&download, Packing::ZipFolder)
        };

        let error = install(&store, &download, &asset).unwrap_err();

        assert!(matches!(error, Error::MissingMember { .. }), "{error}");
        assert!(!dir.path().join("server/b1").exists());
    }

    #[test]
    fn a_missing_member_is_reported() {
        let download = zip_with("other.txt", CONTENT);
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(
            &download,
            Packing::Zip {
                member: "lib/runtime.dll",
            },
        );

        let error = install(&store, &download, &asset).unwrap_err();

        assert!(matches!(error, Error::MissingMember { .. }), "{error}");
    }

    #[test]
    fn removing_keeps_what_another_feature_needs() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let shared = asset(CONTENT, Packing::Plain);
        install(&store, CONTENT, &shared).unwrap();

        store.remove(&[shared], &[shared]).unwrap();
        assert!(store.has_all(&[shared]));

        store.remove(&[shared], &[]).unwrap();
        assert!(!store.has_all(&[shared]));
    }
}
