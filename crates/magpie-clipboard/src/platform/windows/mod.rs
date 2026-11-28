//! Windows backend.
//!
//! A dedicated thread owns a message-only window registered with
//! `AddClipboardFormatListener`, so changes arrive as `WM_CLIPBOARDUPDATE`
//! messages instead of being polled. Reads and writes go through
//! `clipboard-win`; only the source-application lookup needs raw Win32 calls.

mod content;
mod source_app;

use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use clipboard_win::Monitor;
use clipboard_win::monitor::Shutdown;
use magpie_core::{Capture, ClipboardContent};

use self::source_app::{Origin, SourceResolver};
use crate::{CaptureHandler, Error, Result};

const WATCHER_THREAD_NAME: &str = "magpie-clipboard";

pub(crate) struct Backend {
    /// The clipboard sequence number right after Magpie's last write. The
    /// lock is held for the whole write, so the watcher cannot compare
    /// against a value that is about to change.
    own_sequence: Arc<Mutex<Option<u32>>>,
    shutdown: Option<Shutdown>,
    watcher: Option<JoinHandle<()>>,
}

impl Backend {
    pub(crate) fn start(on_capture: CaptureHandler) -> Result<Self> {
        let own_sequence = Arc::new(Mutex::new(None));
        let watcher_sequence = Arc::clone(&own_sequence);
        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);

        let watcher = thread::Builder::new()
            .name(WATCHER_THREAD_NAME.to_owned())
            .spawn(move || {
                // The monitor's window belongs to the thread that creates it,
                // so it is created here and only its shutdown handle leaves.
                let mut monitor = match Monitor::new() {
                    Ok(monitor) => monitor,
                    Err(error) => {
                        // If `start` stopped waiting, nobody needs the error.
                        ready_sender.send(Err(error.to_string())).ok();
                        return;
                    }
                };
                if ready_sender.send(Ok(monitor.shutdown_channel())).is_ok() {
                    watch(&mut monitor, &watcher_sequence, &on_capture);
                }
            })
            .map_err(|error| Error::Watch(error.to_string()))?;

        let shutdown = ready_receiver
            .recv()
            .map_err(|error| Error::Watch(error.to_string()))?
            .map_err(Error::Watch)?;
        Ok(Self {
            own_sequence,
            shutdown: Some(shutdown),
            watcher: Some(watcher),
        })
    }

    pub(crate) fn write(&self, content: &ClipboardContent) -> Result<()> {
        let mut own_sequence = self
            .own_sequence
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        content::write(content)?;
        *own_sequence = clipboard_win::seq_num().map(std::num::NonZeroU32::get);
        Ok(())
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        // Dropping the shutdown handle wakes the watcher, which then exits.
        drop(self.shutdown.take());
        if let Some(watcher) = self.watcher.take()
            && watcher.join().is_err()
        {
            tracing::error!("the clipboard watcher thread panicked");
        }
    }
}

impl std::fmt::Debug for Backend {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Backend")
            .field("watching", &self.watcher.is_some())
            .finish_non_exhaustive()
    }
}

fn watch(monitor: &mut Monitor, own_sequence: &Mutex<Option<u32>>, on_capture: &CaptureHandler) {
    let mut sources = SourceResolver::default();
    loop {
        match monitor.recv() {
            Ok(true) => {
                if let Some(capture) = capture_change(own_sequence, &mut sources) {
                    on_capture(capture);
                }
            }
            Ok(false) => break,
            Err(error) => {
                tracing::error!(%error, "stopped watching the clipboard");
                break;
            }
        }
    }
}

/// Reads the clipboard after a change, or `None` when the change must not be
/// recorded: Magpie's own write, a private copy, or nothing readable.
fn capture_change(
    own_sequence: &Mutex<Option<u32>>,
    sources: &mut SourceResolver,
) -> Option<Capture> {
    let current = clipboard_win::seq_num().map(std::num::NonZeroU32::get);
    if current.is_some() && *own_sequence.lock().unwrap_or_else(PoisonError::into_inner) == current
    {
        return None;
    }

    let source = match sources.resolve() {
        Origin::Magpie => return None,
        Origin::Application(app) => Some(app),
        Origin::Unknown => None,
    };
    match content::read() {
        Ok(Some(content)) => Some(Capture { content, source }),
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(%error, "could not read the clipboard after a change");
            None
        }
    }
}
