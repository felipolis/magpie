//! One backend per operating system.
//!
//! Every backend exposes the same surface:
//!
//! ```ignore
//! pub(crate) struct Backend;
//! impl Backend {
//!     pub(crate) fn start(on_capture: CaptureHandler) -> Result<Self>;
//!     pub(crate) fn write(&self, content: &ClipboardContent) -> Result<()>;
//! }
//! // Dropping the backend stops the watcher and waits for its thread.
//! ```

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::Backend;
#[cfg(target_os = "macos")]
pub(crate) use macos::Backend;
#[cfg(windows)]
pub(crate) use windows::Backend;
