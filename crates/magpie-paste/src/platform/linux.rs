//! Linux: the active window of an X11 session, activated again through the
//! window manager's `_NET_ACTIVE_WINDOW` request.
//!
//! Wayland deliberately keeps applications from typing into one another, so
//! there Magpie only copies and the user pastes.

use std::env;
use std::sync::OnceLock;

use x11rb::CURRENT_TIME;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, KeyButMask, Window,
};
use x11rb::rust_connection::RustConnection;

use crate::Availability;

const WAYLAND_UNSUPPORTED: &str =
    "Wayland does not let applications type into each other; press Ctrl+V to paste";
const NO_DISPLAY: &str = "no X11 display is available; press Ctrl+V to paste";
/// The `_NET_ACTIVE_WINDOW` source value for a request from an application.
const SOURCE_APPLICATION: u32 = 1;
/// Property formats count in 32-bit units.
const FORMAT_32: u8 = 32;

#[derive(Debug)]
pub(crate) struct Target {
    window: Window,
}

impl Target {
    pub(crate) fn capture() -> Option<Self> {
        let display = display()?;
        let window = display.active_window()?;
        let own = std::process::id();
        (display.process_of(window) != Some(own)).then_some(Self { window })
    }

    pub(crate) fn focus(&self) {
        if let Some(display) = display() {
            display.activate(self.window);
        }
    }

    pub(crate) fn has_focus(&self) -> bool {
        display().and_then(Display::active_window) == Some(self.window)
    }
}

pub(crate) fn availability() -> Availability {
    if on_wayland() {
        Availability::Unavailable(WAYLAND_UNSUPPORTED)
    } else if display().is_none() {
        Availability::Unavailable(NO_DISPLAY)
    } else {
        Availability::Available
    }
}

pub(crate) fn modifiers_held() -> bool {
    display().is_some_and(Display::modifiers_held)
}

fn on_wayland() -> bool {
    env::var_os("WAYLAND_DISPLAY").is_some()
        || env::var("XDG_SESSION_TYPE").is_ok_and(|session| session == "wayland")
}

/// The X11 connection, opened once for the life of the process.
fn display() -> Option<&'static Display> {
    static DISPLAY: OnceLock<Option<Display>> = OnceLock::new();
    DISPLAY
        .get_or_init(|| (!on_wayland()).then(Display::open).flatten())
        .as_ref()
}

#[derive(Debug)]
struct Display {
    connection: RustConnection,
    root: Window,
    active_window: Atom,
    window_process: Atom,
}

impl Display {
    fn open() -> Option<Self> {
        let (connection, screen) = x11rb::connect(None).ok()?;
        let root = connection.setup().roots.get(screen)?.root;
        let intern = |name: &[u8]| -> Option<Atom> {
            Some(connection.intern_atom(false, name).ok()?.reply().ok()?.atom)
        };
        let active_window = intern(b"_NET_ACTIVE_WINDOW")?;
        let window_process = intern(b"_NET_WM_PID")?;
        Some(Self {
            connection,
            root,
            active_window,
            window_process,
        })
    }

    fn active_window(&self) -> Option<Window> {
        self.property(self.root, self.active_window, AtomEnum::WINDOW)
            .filter(|&window| window != x11rb::NONE)
    }

    fn process_of(&self, window: Window) -> Option<u32> {
        self.property(window, self.window_process, AtomEnum::CARDINAL)
    }

    /// Asks the window manager to activate `window`, as pagers and docks do.
    fn activate(&self, window: Window) {
        let request = ClientMessageEvent::new(
            FORMAT_32,
            window,
            self.active_window,
            [SOURCE_APPLICATION, CURRENT_TIME, x11rb::NONE, 0, 0],
        );
        let sent = self.connection.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            request,
        );
        if sent.is_ok() {
            self.connection.flush().ok();
        }
    }

    fn modifiers_held(&self) -> bool {
        let held = KeyButMask::SHIFT | KeyButMask::CONTROL | KeyButMask::MOD1 | KeyButMask::MOD4;
        self.connection
            .query_pointer(self.root)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|pointer| pointer.mask.intersects(held))
    }

    /// The first 32-bit value of a window property.
    fn property(&self, window: Window, property: Atom, kind: AtomEnum) -> Option<u32> {
        let reply = self
            .connection
            .get_property(false, window, property, kind, 0, 1)
            .ok()?
            .reply()
            .ok()?;
        reply.value32()?.next()
    }
}
