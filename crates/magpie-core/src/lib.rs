//! The clipboard history domain of Magpie.
//!
//! This crate knows nothing about windows, trays or operating systems. Platform
//! adapters hand it a [`Capture`] whenever something is copied, and the
//! [`History`] decides whether to keep it, stores it in SQLite, and answers the
//! queries the interface makes: listing, searching, pinning and retention.

mod capture;
mod classify;
mod clip;
mod error;
mod history;
mod query;
mod settings;
mod storage;
mod thumbnail;
mod time;

pub use capture::{Capture, ClipboardContent, PngImage, SourceApp};
pub use clip::{
    ClipDetail, ClipId, ClipKind, ClipSummary, FileEntry, ImageSize, SourceId, SourceSummary,
};
pub use error::{Error, Result};
pub use history::{
    History, PendingVector, RecordOutcome, Relevance, SkipReason, VectorInput, VectorSource,
};
pub use magpie_detect::{ContentType, Sensitive};
pub use query::{ClipFilter, ClipQuery};
pub use settings::{
    DEFAULT_SHORTCUT, HISTORY_LIMIT_RANGE, IgnoredApp, PickAction, RETENTION_DAYS_RANGE,
    SECRET_LIFETIME_MINUTES, SecretHandling, Settings, Theme,
};
pub use storage::encryption::DatabaseKey;
pub use time::Timestamp;
