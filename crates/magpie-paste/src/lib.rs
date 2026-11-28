//! Pasting into the application the user was working in.
//!
//! Before Magpie shows itself, [`PasteTarget::capture`] remembers the
//! application that has keyboard focus. After a clip is put on the clipboard,
//! [`paste_into`] gives that application its focus back and sends the paste
//! keystroke, as if the user had pressed Ctrl+V (Cmd+V on macOS).
//!
//! Each platform has its own limits; [`availability`] reports them.

mod platform;

use std::thread;
use std::time::{Duration, Instant};

use enigo::{Direction, Enigo, Key, Keyboard};

/// How long the previous application may take to get its focus back.
const FOCUS_TIMEOUT: Duration = Duration::from_millis(300);
/// How long to wait for the user to let go of the keys they picked the clip
/// with, so they do not combine with the paste keystroke.
const MODIFIER_TIMEOUT: Duration = Duration::from_secs(1);
/// How often focus and key states are checked while waiting.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// The key that pastes when combined with the letter V.
#[cfg(target_os = "macos")]
const PASTE_MODIFIER: Key = Key::Meta;
#[cfg(not(target_os = "macos"))]
const PASTE_MODIFIER: Key = Key::Control;
const PASTE_LETTER: char = 'v';

/// Failures while pasting. The clip is already on the clipboard by then, so
/// the user can always still paste it themselves.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("pasting into other applications is not possible here: {0}")]
    Unsupported(&'static str),

    #[error("the previous application could not get its focus back")]
    Focus,

    #[error("the paste keystroke could not be sent: {0}")]
    Input(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Whether this system lets Magpie paste into other applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    Available,
    /// Pasting is not possible; the reason is meant for the user.
    Unavailable(&'static str),
}

/// The application that had keyboard focus before Magpie showed itself.
#[derive(Debug)]
pub struct PasteTarget(platform::Target);

impl PasteTarget {
    /// The application that has keyboard focus now, or `None` when it is
    /// Magpie itself or the platform cannot tell.
    #[must_use]
    pub fn capture() -> Option<Self> {
        platform::Target::capture().map(Self)
    }

    /// Asks for keyboard focus to go back to this application.
    ///
    /// Call it on the user-interface thread: Windows only lets the thread
    /// whose window is in front hand the foreground to another window.
    pub fn focus(&self) {
        self.0.focus();
    }
}

/// Whether pasting into other applications works on this system.
#[must_use]
pub fn availability() -> Availability {
    platform::availability()
}

/// Waits for `target`, when known, to have keyboard focus again (after
/// [`PasteTarget::focus`]), then sends it the paste keystroke. It blocks
/// while waiting, so call it off the user-interface thread.
///
/// # Errors
/// Returns [`Error::Unsupported`] where the platform forbids it,
/// [`Error::Focus`] when the target does not regain focus in time, and
/// [`Error::Input`] when the keystroke cannot be sent.
pub fn paste_into(target: Option<&PasteTarget>) -> Result<()> {
    if let Availability::Unavailable(reason) = availability() {
        return Err(Error::Unsupported(reason));
    }
    if let Some(PasteTarget(target)) = target
        && !wait_until(FOCUS_TIMEOUT, || target.has_focus())
    {
        return Err(Error::Focus);
    }
    // Keys still held from the shortcut would turn Ctrl+V into, say,
    // Ctrl+Shift+V. If they are never released, paste anyway.
    wait_until(MODIFIER_TIMEOUT, || !platform::modifiers_held());
    send_paste_keystroke()
}

fn send_paste_keystroke() -> Result<()> {
    let input = |error: enigo::InputError| Error::Input(error.to_string());
    let mut enigo =
        Enigo::new(&enigo::Settings::default()).map_err(|error| Error::Input(error.to_string()))?;
    enigo.key(PASTE_MODIFIER, Direction::Press).map_err(input)?;
    let pasted = enigo.key(Key::Unicode(PASTE_LETTER), Direction::Click);
    // Release the modifier even if the letter failed, so it never sticks.
    enigo
        .key(PASTE_MODIFIER, Direction::Release)
        .map_err(input)?;
    pasted.map_err(input)
}

/// Checks `condition` until it holds or `timeout` passes; returns whether it
/// held.
fn wait_until(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_stops_as_soon_as_the_condition_holds() {
        let mut checks = 0;
        let held = wait_until(Duration::from_secs(5), || {
            checks += 1;
            checks == 3
        });
        assert!(held);
        assert_eq!(checks, 3);
    }

    #[test]
    fn waiting_gives_up_after_the_timeout() {
        let started = Instant::now();
        assert!(!wait_until(POLL_INTERVAL * 2, || false));
        assert!(started.elapsed() >= POLL_INTERVAL * 2);
    }
}
