use std::fmt;
use std::str::FromStr;

use magpie_detect::{ContentType, Sensitive};
use rusqlite::ToSql;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

use crate::time::Timestamp;

macro_rules! row_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(i64);

        impl $name {
            #[must_use]
            pub const fn new(value: i64) -> Self {
                Self(value)
            }

            #[must_use]
            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl ToSql for $name {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                self.0.to_sql()
            }
        }

        impl FromSql for $name {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                i64::column_result(value).map(Self)
            }
        }
    };
}

row_id!(
    /// Identifies one entry of the history.
    ClipId
);

row_id!(
    /// Identifies an application that content was copied from.
    SourceId
);

/// What a clip holds, which decides how it is shown and filtered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClipKind {
    Text,
    Link,
    Image,
    Files,
}

impl ClipKind {
    /// The name stored in the database.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Link => "link",
            Self::Image => "image",
            Self::Files => "files",
        }
    }
}

impl FromStr for ClipKind {
    type Err = UnknownClipKind;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "text" => Ok(Self::Text),
            "link" => Ok(Self::Link),
            "image" => Ok(Self::Image),
            "files" => Ok(Self::Files),
            other => Err(UnknownClipKind(other.to_owned())),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("unknown clip kind `{0}`")]
pub struct UnknownClipKind(String);

impl ToSql for ClipKind {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for ClipKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

/// The application a clip came from, as listed next to the clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSummary {
    pub id: SourceId,
    pub name: String,
    pub identity: String,
    pub has_icon: bool,
}

/// Pixel dimensions of an image clip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}

/// The light view of a clip used by lists: everything but the payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSummary {
    pub id: ClipId,
    pub kind: ClipKind,
    /// What a text clip is beyond being text, when a rule recognised it.
    pub content_type: Option<ContentType>,
    /// The kind of secret the clip holds; the interface hides its content.
    pub sensitive: Option<Sensitive>,
    /// A single-line excerpt of the content, ready to display.
    pub summary: String,
    /// Whether the clip also carries HTML or RTF next to its plain text.
    pub has_formatting: bool,
    pub image: Option<ImageSize>,
    pub file_count: u32,
    pub source: Option<SourceSummary>,
    pub pinned: bool,
    /// When this content was first copied.
    pub created_at: Timestamp,
    /// When this content was last copied, by the user or through Magpie.
    pub copied_at: Timestamp,
    pub copy_count: u32,
    pub size_bytes: u64,
}

/// A file referenced by a files clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    /// Whether the file is still at that path.
    pub exists: bool,
}

/// Everything the preview needs to show one clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipDetail {
    #[serde(flatten)]
    pub summary: ClipSummary,
    /// The plain text, cut to a length the preview can render quickly.
    pub text: Option<String>,
    /// Whether `text` is only the beginning of the stored text.
    pub text_truncated: bool,
    pub html: Option<String>,
    pub files: Vec<FileEntry>,
    /// The text read from an image, once it was read and held any.
    pub image_text: Option<String>,
    /// What the assistant says an image shows, once described.
    pub image_description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_through_its_stored_name() {
        for kind in [
            ClipKind::Text,
            ClipKind::Link,
            ClipKind::Image,
            ClipKind::Files,
        ] {
            assert_eq!(kind.as_str().parse::<ClipKind>().ok(), Some(kind));
        }
    }

    #[test]
    fn unknown_kind_names_are_rejected() {
        assert!("audio".parse::<ClipKind>().is_err());
    }
}
