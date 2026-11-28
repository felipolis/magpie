//! One implementation per operating system, each providing:
//!
//! ```ignore
//! pub(crate) struct Target;
//! impl Target {
//!     pub(crate) fn capture() -> Option<Self>;
//!     pub(crate) fn focus(&self);
//!     pub(crate) fn has_focus(&self) -> bool;
//! }
//! pub(crate) fn availability() -> Availability;
//! pub(crate) fn modifiers_held() -> bool;
//! ```

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::{Target, availability, modifiers_held};
#[cfg(target_os = "macos")]
pub(crate) use macos::{Target, availability, modifiers_held};
#[cfg(windows)]
pub(crate) use windows::{Target, availability, modifiers_held};
