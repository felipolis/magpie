//! Shared state, owned by Tauri and reached from commands and threads.

use std::sync::{Mutex, MutexGuard, PoisonError};

use magpie_clipboard::SystemClipboard;
use magpie_core::History;
use magpie_paste::PasteTarget;

/// The clipboard history. Every access is short, so one lock is enough.
#[derive(Debug)]
pub(crate) struct HistoryState {
    history: Mutex<History>,
    encrypted: bool,
}

impl HistoryState {
    pub(crate) fn new(history: History, encrypted: bool) -> Self {
        Self {
            history: Mutex::new(history),
            encrypted,
        }
    }

    /// Whether the history file is encrypted on disk.
    pub(crate) fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// The history, even if a thread panicked while holding it: every
    /// change is a database transaction, so a panic cannot leave it halfway.
    pub(crate) fn lock(&self) -> MutexGuard<'_, History> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The system clipboard connection, which also keeps the watcher running.
#[derive(Debug)]
pub(crate) struct ClipboardState(Mutex<SystemClipboard>);

impl ClipboardState {
    pub(crate) fn new(clipboard: SystemClipboard) -> Self {
        Self(Mutex::new(clipboard))
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, SystemClipboard> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The application the user was in when Magpie opened its picker: where a
/// picked clip is pasted.
#[derive(Debug, Default)]
pub(crate) struct PasteState(Mutex<Option<PasteTarget>>);

impl PasteState {
    pub(crate) fn remember(&self, target: Option<PasteTarget>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = target;
    }

    /// The remembered application, forgotten once taken: each opening of
    /// the picker pastes at most once.
    pub(crate) fn take(&self) -> Option<PasteTarget> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}
