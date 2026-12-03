use crate::clip::ClipId;

/// Everything that can go wrong inside the clipboard history.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("database migration failed: {0}")]
    Migration(#[from] rusqlite_migration::Error),

    #[error("image could not be processed: {0}")]
    Image(#[from] image::ImageError),

    #[error("stored data could not be decoded: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("could not prepare the data directory: {0}")]
    Io(#[from] std::io::Error),

    #[error("clip {0} does not exist")]
    ClipNotFound(ClipId),

    #[error("invalid settings: {0}")]
    InvalidSettings(String),

    #[error("the history file is encrypted with a different key")]
    Unreadable,

    #[error("the history could not be encrypted: {0}")]
    EncryptionFailed(String),

    #[error("no encryption key could be made: {0}")]
    Random(getrandom::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
