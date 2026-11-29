//! Records every clipboard change into the history.

use magpie_clipboard::SystemClipboard;
use magpie_core::{Capture, RecordOutcome, Timestamp};
use tauri::{AppHandle, Manager};

use crate::events;
use crate::state::HistoryState;

/// Starts watching the clipboard. The returned connection must be kept
/// alive: dropping it stops the watcher.
pub(crate) fn start(app: AppHandle) -> magpie_clipboard::Result<SystemClipboard> {
    SystemClipboard::watch(move |capture| record(&app, capture))
}

/// Records a copy, as the watcher does for every clipboard change. Magpie's
/// own writes are not seen by the watcher, so new text it writes comes here.
pub(crate) fn record(app: &AppHandle, capture: Capture) {
    let outcome = app
        .state::<HistoryState>()
        .lock()
        .record(capture, Timestamp::now());
    match outcome {
        Ok(RecordOutcome::Added(_) | RecordOutcome::Refreshed(_)) => {
            events::clip_recorded(app);
            events::history_changed(app);
        }
        Ok(RecordOutcome::Skipped(reason)) => tracing::debug!(?reason, "a copy was not recorded"),
        Err(error) => tracing::error!(%error, "a copy could not be recorded"),
    }
}
