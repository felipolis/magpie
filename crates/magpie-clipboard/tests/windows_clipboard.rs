//! End-to-end checks against the real Windows clipboard.
//!
//! They replace whatever is on the clipboard, so they only run on request:
//! `cargo test -p magpie-clipboard -- --ignored --test-threads=1`.
#![cfg(windows)]

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use clipboard_win::options::NoClear;
use clipboard_win::{Clipboard, raw};
use magpie_clipboard::SystemClipboard;
use magpie_core::{Capture, ClipboardContent};

/// How long a change may take to reach the watcher.
const DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);
const OPEN_ATTEMPTS: usize = 10;

fn watch() -> (SystemClipboard, Receiver<Capture>) {
    let (sender, receiver) = mpsc::channel();
    let clipboard = SystemClipboard::watch(move |capture| {
        sender.send(capture).ok();
    })
    .expect("watcher starts");
    (clipboard, receiver)
}

/// Copies text the way another application would.
fn copy_from_elsewhere(text: &str, private: bool) {
    let _open = Clipboard::new_attempts(OPEN_ATTEMPTS).expect("clipboard opens");
    raw::empty().expect("clipboard empties");
    raw::set_string_with(text, NoClear).expect("text is set");
    if private {
        let marker = raw::register_format("ExcludeClipboardContentFromMonitorProcessing")
            .expect("format registers");
        raw::set_without_clear(marker.get(), &[0]).expect("marker is set");
    }
}

#[test]
#[ignore = "replaces the content of the system clipboard"]
fn copies_from_other_applications_are_captured() {
    let (_clipboard, captures) = watch();

    copy_from_elsewhere("magpie integration test", false);

    let capture = captures
        .recv_timeout(DELIVERY_TIMEOUT)
        .expect("capture arrives");
    assert_eq!(
        capture.content.text.as_deref(),
        Some("magpie integration test")
    );
}

#[test]
#[ignore = "replaces the content of the system clipboard"]
fn magpie_does_not_capture_its_own_writes() {
    let (clipboard, captures) = watch();

    clipboard
        .write(&ClipboardContent {
            text: Some("written by magpie".into()),
            html: Some("<b>written by magpie</b>".into()),
            ..ClipboardContent::default()
        })
        .expect("write succeeds");

    assert!(captures.recv_timeout(DELIVERY_TIMEOUT).is_err());
    let mut text = String::new();
    {
        let _open = Clipboard::new_attempts(OPEN_ATTEMPTS).expect("clipboard opens");
        clipboard_win::Getter::read_clipboard(&clipboard_win::formats::Unicode, &mut text)
            .expect("text readable");
    }
    assert_eq!(text, "written by magpie");
}

#[test]
#[ignore = "replaces the content of the system clipboard"]
fn copies_marked_private_are_not_captured() {
    let (_clipboard, captures) = watch();

    copy_from_elsewhere("hunter2", true);

    assert!(captures.recv_timeout(DELIVERY_TIMEOUT).is_err());
}
