//! Recognises what a copied text is and whether it is a secret.
//!
//! Everything here is fixed rules, run in microseconds on the computer:
//! no model, no network. [`content_type`] says what the text is, so the
//! interface can show it well and offer the right actions; [`sensitive`]
//! says whether it is a secret Magpie should hide or forget.

mod checks;
mod content;
mod sensitive;

pub use content::{ContentType, UnknownContentType, content_type};
pub use sensitive::{Sensitive, UnknownSensitive, sensitive};
