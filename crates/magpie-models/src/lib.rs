//! The local AI models Magpie can use, and the ONNX Runtime library that
//! runs them: none ship with the app. Each is downloaded only when the user
//! turns on the feature that needs it, pinned to one version and checked
//! against its SHA-256 before it is used.

mod asset;
pub mod catalog;
mod error;
mod memory;
mod store;

pub use asset::{Asset, Packing};
pub use catalog::Feature;
pub use error::{Error, Result};
pub use memory::local_ai_features;
pub use store::{Cleared, ModelStore, Progress};
