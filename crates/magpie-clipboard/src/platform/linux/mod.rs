//! Linux clipboard backend: Wayland through the data-control protocol, X11
//! through `XFixes` and ICCCM selection transfers.
//!
//! # Choosing a display server
//!
//! Wayland is tried first. Ordinary Wayland clients only see the clipboard
//! while they have keyboard focus, so a background watcher needs the
//! privileged data-control protocol: `ext-data-control-v1` (preferred) or
//! `wlr-data-control-unstable-v1`. wlroots compositors (Sway, Hyprland, …),
//! KDE Plasma, COSMIC and niri offer one of them. GNOME's Mutter offers
//! neither, so there Magpie falls back to X11 through `XWayland`, which only
//! sees what Mutter mirrors to the X11 `CLIPBOARD` selection.
//!
//! # What is supported
//!
//! | | Wayland (data-control) | X11 |
//! |---|---|---|
//! | Change notification | `selection` events | `XFixes` `SelectionNotify` events |
//! | Formats | every MIME type, see `formats` | the same, as target atoms (INCR included) |
//! | Password managers | `x-kde-passwordManagerHint: secret` | the same target |
//! | Own writes | marker MIME type | owner window, and the marker target |
//! | Source application | never: Wayland does not expose it | active window → `/proc/<pid>/exe` |
//!
//! Only the `CLIPBOARD` selection is watched; the primary selection (text
//! highlighted with the mouse) is ignored. Content already on the clipboard
//! when watching starts is not reported.

mod formats;
mod watcher;
mod wayland;
mod x11;

use std::time::Duration;

use magpie_core::ClipboardContent;

use crate::{CaptureHandler, Result};

/// How long one format may take to arrive from the application that owns
/// the clipboard before Magpie gives up on that format.
///
/// Applications produce some formats lazily (an image is often encoded only
/// when asked for), so this allows for a slow encoder, while still bounding
/// how long a hung application can stall the watcher.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(2);

/// The clipboard of the running display server. Dropping it stops watching
/// and waits for the watcher thread.
#[derive(Debug)]
pub(crate) struct Backend(DisplayServer);

/// The display-server backend in use.
#[derive(Debug)]
enum DisplayServer {
    Wayland(wayland::Backend),
    X11(x11::Backend),
}

impl Backend {
    pub(crate) fn start(on_capture: CaptureHandler) -> Result<Self> {
        let display_server = match wayland::Session::connect() {
            Some(session) => DisplayServer::Wayland(wayland::Backend::start(session, on_capture)?),
            None => DisplayServer::X11(x11::Backend::start(on_capture)?),
        };
        Ok(Self(display_server))
    }

    pub(crate) fn write(&self, content: &ClipboardContent) -> Result<()> {
        match &self.0 {
            DisplayServer::Wayland(backend) => backend.write(content),
            DisplayServer::X11(backend) => backend.write(content),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backend_can_be_shared_across_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Backend>();
    }
}
