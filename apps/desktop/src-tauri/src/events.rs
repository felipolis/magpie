//! Events sent to the interface. The names are mirrored in
//! `src/lib/ipc/events.ts`.

use magpie_core::Settings;
use tauri::{AppHandle, Emitter};

use crate::tray;

/// The history changed: a copy was recorded, or clips were removed.
const HISTORY_CHANGED: &str = "history-changed";
/// The settings changed; the payload is the new settings.
const SETTINGS_CHANGED: &str = "settings-changed";
/// The popup was just shown; its interface resets for a fresh search.
pub(crate) const POPUP_SHOWN: &str = "popup-shown";

/// Tells every window, and the tray menu, that the history changed.
pub(crate) fn history_changed(app: &AppHandle) {
    if let Err(error) = app.emit(HISTORY_CHANGED, ()) {
        tracing::warn!(%error, "could not announce a history change");
    }
    tray::refresh(app);
}

/// Tells every window, and the tray menu, that the settings changed.
pub(crate) fn settings_changed(app: &AppHandle, settings: &Settings) {
    if let Err(error) = app.emit(SETTINGS_CHANGED, settings) {
        tracing::warn!(%error, "could not announce a settings change");
    }
    tray::refresh(app);
}
