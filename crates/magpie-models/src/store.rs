use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::asset::{Asset, Packing};
use crate::error::{Error, Result};

/// Marks a folder whose files in use are deleted on the next start.
const CLEAR_ON_START: &str = ".clear-on-start";
/// Bytes read from the network and written to disk at a time.
const CHUNK_BYTES: usize = 64 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the server may take to answer, and each read to bring data: a
/// stalled transfer fails, while a whole download has no time limit.
const STALL_TIMEOUT: Duration = Duration::from_secs(60);
/// A download carries this suffix until it is whole and checked.
const DOWNLOAD_SUFFIX: &str = "download";
/// A file being unpacked from a download carries this one until it is whole.
const PARTIAL_SUFFIX: &str = "part";

/// What clearing the folder achieved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cleared {
    All,
    /// Some files were in use; they go the next time the app starts.
    OnNextStart,
}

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

    /// Bytes still to download for these assets, 0 when all are here.
    #[must_use]
    pub fn missing_size(&self, assets: &[Asset]) -> u64 {
        assets
            .iter()
            .filter(|asset| !self.path(asset).is_file())
            .map(|asset| asset.size)
            .sum()
    }

    /// Bytes the folder takes on disk, partial downloads included.
    #[must_use]
    pub fn size(&self) -> u64 {
        folder_size(&self.root)
    }

    /// Deletes everything in the folder: every model and runtime, and any
    /// partial download. A file in use (on Windows, a runtime library the
    /// app loaded) stays, and the folder is marked so that
    /// [`ModelStore::finish_clearing`] deletes it on the next start.
    ///
    /// # Errors
    /// Fails when a file in use remains and the mark cannot be written.
    pub fn clear(&self) -> Result<Cleared> {
        delete_all(&self.root);
        if !self.root.exists() {
            return Ok(Cleared::All);
        }
        fs::write(self.root.join(CLEAR_ON_START), [])?;
        Ok(Cleared::OnNextStart)
    }

    /// Whether files in use are waiting to be deleted on the next start.
    #[must_use]
    pub fn clearing_pending(&self) -> bool {
        self.root.join(CLEAR_ON_START).exists()
    }

    /// Deletes what an earlier [`ModelStore::clear`] could not, before
    /// anything loads a file from the folder again.
    pub fn finish_clearing(&self) {
        if self.clearing_pending() {
            delete_all(&self.root);
        }
    }

    /// Deletes files and folders of earlier versions (paths inside the
    /// folder), before anything loads one.
    pub fn remove_retired(&self, retired: &[&str]) {
        for path in retired {
            let path = self.root.join(path);
            if path.is_dir() {
                delete_all(&path);
            } else if path.is_file()
                && let Err(error) = fs::remove_file(&path)
            {
                tracing::debug!(%error, path = %path.display(), "a retired file stays for now");
            }
        }
    }

    /// Downloads every asset that is not there yet. Blocks until done, so it
    /// belongs on a background thread; `cancel` stops it between chunks.
    /// Installing again cancels a clear waiting for the next start: the
    /// files are wanted after all.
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
        if self.clearing_pending() {
            fs::remove_file(self.root.join(CLEAR_ON_START))?;
        }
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
        let written = write_hashed(&mut download, &partial, asset, cancel, on_bytes)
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

/// Deletes every file and folder it can under `folder`, and `folder`
/// itself once empty, going on past files in use.
fn delete_all(folder: &Path) {
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                delete_all(&path);
            } else if let Err(error) = fs::remove_file(&path) {
                tracing::debug!(%error, path = %path.display(), "a file in use stays for now");
            }
        }
    }
    let _ = fs::remove_dir(folder);
}

fn folder_size(folder: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(metadata) if metadata.is_dir() => folder_size(&entry.path()),
            Ok(metadata) => metadata.len(),
            Err(_) => 0,
        })
        .sum()
}

fn client() -> Result<reqwest::blocking::Client> {
    // Several parts of the app may install the provider; the first one wins.
    let _ = rustls::crypto::ring::default_provider().install_default();
    Ok(reqwest::blocking::Client::builder()
        .user_agent(concat!("Magpie/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT_TIMEOUT)
        // The blocking client applies this to the response and to each read,
        // not to the whole transfer.
        .timeout(STALL_TIMEOUT)
        .build()?)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

/// Writes a download to `path` while hashing it. A download larger than
/// the asset stops there, before it fills the disk.
fn write_hashed(
    download: &mut impl Read,
    path: &Path,
    asset: &Asset,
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
        if size > asset.size {
            return Err(Error::Size {
                file: asset.path.to_owned(),
                expected: asset.size,
                actual: size,
            });
        }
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
    fn retired_files_go_and_the_rest_stays() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        fs::create_dir_all(dir.path().join("llama.cpp/old")).unwrap();
        fs::write(dir.path().join("llama.cpp/old/llama-server"), b"old").unwrap();
        fs::create_dir_all(dir.path().join("llama.cpp/new")).unwrap();
        fs::write(dir.path().join("llama.cpp/new/llama-server"), b"new").unwrap();

        store.remove_retired(&["llama.cpp/old", "llama.cpp/missing"]);

        assert!(!dir.path().join("llama.cpp/old").exists());
        assert!(dir.path().join("llama.cpp/new/llama-server").is_file());
    }

    #[test]
    fn the_folder_size_counts_everything_and_clearing_empties_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path().join("models"));
        let asset = asset(CONTENT, Packing::Plain);
        install(&store, CONTENT, &asset).unwrap();
        fs::write(dir.path().join("models/model/leftover.download"), b"abc").unwrap();

        assert_eq!(store.size(), CONTENT.len() as u64 + 3);

        assert_eq!(store.clear().unwrap(), Cleared::All);
        assert_eq!(store.size(), 0);
        assert!(!store.has_all(&[asset]));
        assert!(!store.clearing_pending());
        assert_eq!(store.clear().unwrap(), Cleared::All);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_in_use_is_deleted_on_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path().join("models"));
        let asset = asset(CONTENT, Packing::Plain);
        install(&store, CONTENT, &asset).unwrap();
        // Windows refuses to delete a file opened without delete sharing, as
        // it does a loaded library.
        let in_use = {
            use std::os::windows::fs::OpenOptionsExt as _;
            /// Read sharing only: no `FILE_SHARE_DELETE`.
            const FILE_SHARE_READ: u32 = 1;
            fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(store.path(&asset))
                .unwrap()
        };

        assert_eq!(store.clear().unwrap(), Cleared::OnNextStart);
        assert!(store.clearing_pending());

        drop(in_use);
        store.finish_clearing();
        assert!(!dir.path().join("models").exists());
    }

    #[cfg(windows)]
    #[test]
    fn installing_again_cancels_a_pending_clear() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path().join("models"));
        let asset = asset(CONTENT, Packing::Plain);
        install(&store, CONTENT, &asset).unwrap();
        let in_use = {
            use std::os::windows::fs::OpenOptionsExt as _;
            const FILE_SHARE_READ: u32 = 1;
            fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(store.path(&asset))
                .unwrap()
        };
        assert_eq!(store.clear().unwrap(), Cleared::OnNextStart);

        // The file in use is still there, so nothing is downloaded.
        store
            .install(&[asset], &mut |_| {}, &AtomicBool::new(false))
            .unwrap();
        drop(in_use);
        store.finish_clearing();

        assert!(!store.clearing_pending());
        assert!(store.has_all(&[asset]));
    }

    #[test]
    fn a_download_larger_than_the_asset_stops_early() {
        let dir = tempfile::tempdir().unwrap();
        let store = ModelStore::new(dir.path());
        let asset = asset(CONTENT, Packing::Plain);
        let mut endless = CONTENT.repeat(100);
        endless.extend_from_slice(CONTENT);
        let mut received = 0;

        let error = store
            .install_from(
                Cursor::new(endless),
                &asset,
                &AtomicBool::new(false),
                &mut |bytes| received += bytes,
            )
            .unwrap_err();

        assert!(matches!(error, Error::Size { .. }), "{error}");
        assert_eq!(received, 0);
        assert!(!store.has_all(&[asset]));
    }
}
