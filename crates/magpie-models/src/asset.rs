/// How a download becomes the file Magpie uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packing {
    /// The download is the file itself.
    Plain,
    /// The file is one member of a zip archive.
    Zip { member: &'static str },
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
