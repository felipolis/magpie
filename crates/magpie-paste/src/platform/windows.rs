//! Windows: the foreground window, restored with `SetForegroundWindow`.
//!
//! Windows only lets the foreground process hand the foreground to another
//! window, so focus is given back while Magpie's popup still has it.
#![allow(
    unsafe_code,
    reason = "foreground window and key state lookups are Win32 calls"
)]

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
};

use crate::Availability;

/// Keys that change what V does when held with it.
const MODIFIERS: [VIRTUAL_KEY; 5] = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];

#[derive(Debug)]
pub(crate) struct Target {
    /// The window handle, kept as an integer so the target can move between
    /// threads; it is only an identifier, never dereferenced.
    window: isize,
}

impl Target {
    pub(crate) fn capture() -> Option<Self> {
        // SAFETY: GetForegroundWindow takes no arguments and only reads state.
        let window = unsafe { GetForegroundWindow() };
        if window.is_invalid() || owned_by_this_process(window) {
            return None;
        }
        Some(Self {
            window: window.0 as isize,
        })
    }

    pub(crate) fn focus(&self) {
        // SAFETY: SetForegroundWindow accepts any handle; a window that no
        // longer exists only makes it fail, which `has_focus` then reports.
        let _accepted = unsafe { SetForegroundWindow(self.handle()) };
    }

    pub(crate) fn has_focus(&self) -> bool {
        // SAFETY: GetForegroundWindow takes no arguments and only reads state.
        let foreground = unsafe { GetForegroundWindow() };
        foreground == self.handle()
    }

    fn handle(&self) -> HWND {
        HWND(self.window as *mut core::ffi::c_void)
    }
}

pub(crate) fn availability() -> Availability {
    Availability::Available
}

pub(crate) fn modifiers_held() -> bool {
    MODIFIERS.iter().any(|key| {
        // SAFETY: GetAsyncKeyState only reads the key's state.
        let state = unsafe { GetAsyncKeyState(i32::from(key.0)) };
        // The high bit, which makes the value negative, means the key is down.
        state < 0
    })
}

fn owned_by_this_process(window: HWND) -> bool {
    let mut process = 0;
    // SAFETY: `process` is a valid place for the id; an invalid window makes
    // the call return 0 without writing.
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
    process == std::process::id()
}
