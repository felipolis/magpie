//! macOS clipboard backend, on `NSPasteboard`.
//!
//! macOS sends no notification when the pasteboard changes, so the watcher
//! thread polls its `changeCount` and reads the pasteboard when the count
//! moves. Every read and write runs inside an autorelease pool, as the
//! watcher has no run loop to drain one.
//!
//! # Threads
//!
//! `NSPasteboard`, `NSWorkspace`, `NSRunningApplication` and the image
//! classes used here are not main-thread-only (objc2-app-kit does not mark
//! them `MainThreadOnly`), so the watcher uses them from its own thread and
//! [`Backend::write`] from the caller's. A mutex serialises the two, which
//! also lets `write` record its `changeCount` before the watcher can see it.
//! `NSWorkspace` updates `frontmostApplication` on the main thread, which the
//! app's run loop keeps running.
//!
//! # What is skipped
//!
//! - Copies marked with an nspasteboard.org privacy type or 1Password's own
//!   (see [`pasteboard::is_private`]).
//! - Magpie's own writes, by their `changeCount`.
//! - Copies whose source application is Magpie itself.
//! - Content already on the pasteboard when watching starts.

mod pasteboard;
mod source;

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use magpie_core::{Capture, ClipboardContent};
use objc2::rc::autoreleasepool;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::NSInteger;

use self::source::{Origin, SourceApps};
use crate::{CaptureHandler, Error, Result};

/// How often the watcher checks the pasteboard's `changeCount`.
///
/// The check is a single cheap call, but it wakes the thread each time.
/// Shorter intervals catch copies made in quick succession separately (a
/// copy replaced within one interval is never seen) and make captures
/// appear sooner; longer ones save energy. A quarter second is below what
/// people notice and above how fast anyone copies by hand.
const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// The name of the thread that watches the pasteboard.
const THREAD_NAME: &str = "magpie-clipboard";

/// What the backend and its watcher share, behind one mutex.
#[derive(Debug, Default)]
struct Shared {
    /// The `changeCount` right after Magpie's latest write: the watcher
    /// skips the change with this count.
    own_change_count: Option<NSInteger>,
}

/// Watches the general pasteboard. Dropping it stops the watcher thread.
#[derive(Debug)]
pub(crate) struct Backend {
    shared: Arc<Mutex<Shared>>,
    /// Dropping the sender wakes the watcher and tells it to return.
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Backend {
    pub(crate) fn start(on_capture: CaptureHandler) -> Result<Self> {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (stop, stopped) = mpsc::channel();
        let watcher = Watcher::new(Arc::clone(&shared), on_capture);
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || watcher.run(&stopped))
            .map_err(|error| Error::Watch(format!("the watcher thread did not start: {error}")))?;
        Ok(Self {
            shared,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    pub(crate) fn write(&self, content: &ClipboardContent) -> Result<()> {
        let mut shared = lock(&self.shared);
        autoreleasepool(|_| {
            let pasteboard = NSPasteboard::generalPasteboard();
            pasteboard::write(&pasteboard, content)?;
            shared.own_change_count = Some(pasteboard.changeCount());
            Ok(())
        })
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the clipboard watcher thread panicked");
        }
    }
}

/// Locks `shared`, recovering it if a panicking thread poisoned the lock:
/// it only holds a change count, which is valid whatever happened.
fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The watcher thread's state.
struct Watcher {
    shared: Arc<Mutex<Shared>>,
    on_capture: CaptureHandler,
    sources: SourceApps,
    /// The `changeCount` of the content last looked at.
    seen_change_count: NSInteger,
}

impl Watcher {
    fn new(shared: Arc<Mutex<Shared>>, on_capture: CaptureHandler) -> Self {
        // Content already on the pasteboard predates watching: not reported.
        let seen_change_count =
            autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount());
        Self {
            shared,
            on_capture,
            sources: SourceApps::default(),
            seen_change_count,
        }
    }

    /// Polls until the backend drops the stop sender.
    fn run(mut self, stopped: &mpsc::Receiver<()>) {
        while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(POLL_INTERVAL) {
            if let Some(capture) = autoreleasepool(|_| self.poll()) {
                (self.on_capture)(capture);
            }
        }
    }

    /// Reads the pasteboard if it changed since the last poll and the change
    /// may be recorded.
    fn poll(&mut self) -> Option<Capture> {
        let (content, declared_source) = {
            let shared = lock(&self.shared);
            let pasteboard = NSPasteboard::generalPasteboard();
            let change_count = pasteboard.changeCount();
            if change_count == self.seen_change_count {
                return None;
            }
            self.seen_change_count = change_count;
            if shared.own_change_count == Some(change_count) || pasteboard::is_private(&pasteboard)
            {
                return None;
            }
            let declared_source = pasteboard::declared_source(&pasteboard);
            let content = pasteboard::read(&pasteboard);
            // Another copy landed while reading: leave it to the next poll,
            // which reads it whole.
            if pasteboard.changeCount() != change_count || content == ClipboardContent::default() {
                return None;
            }
            (content, declared_source)
        };

        // Rendering a new source's icon takes a moment: `write` need not wait.
        match self.sources.origin(declared_source.as_deref()) {
            Origin::Magpie => None,
            Origin::Application(source) => Some(Capture { content, source }),
        }
    }
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Watcher")
            .field("sources", &self.sources)
            .field("seen_change_count", &self.seen_change_count)
            .finish_non_exhaustive()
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
