use serde::Deserialize;

/// The most clips one query returns, whatever the caller asks for.
pub(crate) const MAX_PAGE_SIZE: u32 = 500;

/// A page of the history, optionally narrowed by a search and a filter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipQuery {
    /// Words to find in the content or in the source application's name.
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub filter: ClipFilter,
    #[serde(default)]
    pub offset: u32,
    pub limit: u32,
}

impl ClipQuery {
    /// The first page of the whole history.
    #[must_use]
    pub fn first_page(limit: u32) -> Self {
        Self {
            search: String::new(),
            filter: ClipFilter::All,
            offset: 0,
            limit,
        }
    }

    pub(crate) fn page_size(&self) -> u32 {
        self.limit.min(MAX_PAGE_SIZE)
    }
}

/// Which clips a query includes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClipFilter {
    #[default]
    All,
    Text,
    Links,
    Images,
    Files,
    Pinned,
}
