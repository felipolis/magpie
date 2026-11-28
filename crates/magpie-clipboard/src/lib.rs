//! The system clipboard, as Magpie sees it.
//!
//! [`SystemClipboard::watch`] reports every clipboard change as a
//! [`Capture`], and [`SystemClipboard::write`] puts content back. Each
//! operating system has its own backend; all of them:
//!
//! - skip copies that password managers mark as confidential or transient;
//! - skip the change caused by Magpie's own writes;
//! - name the source application when the platform can tell.

mod platform;

use magpie_core::{Capture, ClipboardContent};

/// Failures talking to the system clipboard.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the clipboard could not be accessed: {0}")]
    Access(String),

    #[error("clipboard changes cannot be watched: {0}")]
    Watch(String),

    #[error("the image could not be converted: {0}")]
    Image(#[from] magpie_core::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Receives every clipboard change, on the watcher's own thread.
pub type CaptureHandler = Box<dyn Fn(Capture) + Send + 'static>;

/// A live connection to the system clipboard. Watching stops when dropped.
#[derive(Debug)]
pub struct SystemClipboard {
    backend: platform::Backend,
}

impl SystemClipboard {
    /// Starts watching the clipboard, calling `on_capture` for each change.
    ///
    /// # Errors
    /// Returns [`Error::Watch`] when the platform refuses to report changes.
    pub fn watch(on_capture: impl Fn(Capture) + Send + 'static) -> Result<Self> {
        Ok(Self {
            backend: platform::Backend::start(Box::new(on_capture))?,
        })
    }

    /// Replaces the clipboard content with every format in `content`.
    /// The change this causes is not reported back as a capture.
    ///
    /// # Errors
    /// Returns [`Error::Access`] when the clipboard cannot be opened or
    /// written, and [`Error::Image`] when an image cannot be converted to the
    /// platform's bitmap format.
    pub fn write(&self, content: &ClipboardContent) -> Result<()> {
        self.backend.write(content)
    }
}
