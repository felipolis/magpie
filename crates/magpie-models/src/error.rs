use std::io;

/// Everything that can go wrong while getting or keeping models.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the download failed: {0}")]
    Network(#[from] reqwest::Error),

    #[error("the server answered {status} for {file}")]
    Status { file: String, status: u16 },

    #[error("{file} is not the expected file (its checksum does not match)")]
    Checksum { file: String },

    #[error("{file} has {actual} bytes instead of {expected}")]
    Size {
        file: String,
        expected: u64,
        actual: u64,
    },

    #[error("{member} is missing from the downloaded archive")]
    MissingMember { member: String },

    #[error("the archive could not be read: {0}")]
    Archive(#[from] zip::result::ZipError),

    #[error("the download was cancelled")]
    Cancelled,

    #[error("file error: {0}")]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
