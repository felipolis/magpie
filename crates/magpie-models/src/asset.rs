/// How a download becomes the file Magpie uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packing {
    /// The download is the file itself.
    Plain,
    /// The file is one member of a zip archive.
    Zip { member: &'static str },
    /// The whole zip archive is unpacked into the file's folder, which holds
    /// nothing else; the file is the one that must be there.
    ZipFolder,
    /// The whole gzipped tar archive is unpacked into the file's folder,
    /// without the archive's own top folder `root`.
    TarGzFolder { root: &'static str },
}

impl Packing {
    /// Whether the asset is a whole folder, named after its file's parent.
    #[must_use]
    pub fn is_folder(self) -> bool {
        matches!(self, Self::ZipFolder | Self::TarGzFolder { .. })
    }
}

/// One file Magpie downloads, pinned by the checksum of its download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asset {
    /// Where the file is kept, relative to the models folder.
    pub path: &'static str,
    pub url: &'static str,
    /// SHA-256 of the download, in lowercase hex.
    pub sha256: &'static str,
    /// Size of the download, in bytes.
    pub size: u64,
    pub packing: Packing,
}
