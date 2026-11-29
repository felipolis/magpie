//! Applies the age limit while nothing is being copied.

use std::thread;
use std::time::Duration;

use magpie_core::Timestamp;
use tauri::{AppHandle, Manager};

use crate::events;
use crate::state::HistoryState;

/// How often expired clips are looked for. Secrets live for minutes, so
/// every minute keeps them from outstaying their time by more than that.
const INTERVAL: Duration = Duration::from_secs(60);
const THREAD_NAME: &str = "magpie-retention";

/// Starts a background thread that applies retention once per interval,
/// for as long as the app runs.
pub(crate) fn schedule(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            loop {
                apply(&app);
                thread::sleep(INTERVAL);
            }
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "old clips will only be removed when something is copied");
    }
}

fn apply(app: &AppHandle) {
    let removed = app
        .state::<HistoryState>()
        .lock()
        .apply_retention(Timestamp::now());
    match removed {
        Ok(0) => {}
        Ok(count) => {
            tracing::info!(count, "removed expired clips");
            events::history_changed(app);
        }
        Err(error) => tracing::error!(%error, "expired clips could not be removed"),
    }
}
