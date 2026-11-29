//! Events sent to the interface. The names are mirrored in
//! `src/lib/ipc/events.ts`.

use magpie_core::Settings;
use tauri::{AppHandle, Emitter};

use crate::ai::AiStatus;
use crate::tray;
use crate::updates::AvailableUpdate;

/// The history changed: a copy was recorded, or clips were removed.
const HISTORY_CHANGED: &str = "history-changed";
/// The settings changed; the payload is the new settings.
const SETTINGS_CHANGED: &str = "settings-changed";
/// Something was copied and recorded; the widget reacts to it.
const CLIP_RECORDED: &str = "clip-recorded";
/// A newer version was found; the payload describes it.
const UPDATE_AVAILABLE: &str = "update-available";
/// A local AI feature changed phase or download progress.
const AI_STATUS_CHANGED: &str = "ai-status-changed";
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

/// Tells every window, and the tray menu, that a newer version is ready.
pub(crate) fn update_available(app: &AppHandle, update: &AvailableUpdate) {
    if let Err(error) = app.emit(UPDATE_AVAILABLE, update) {
        tracing::warn!(%error, "could not announce a newer version");
    }
    tray::refresh(app);
}

/// Tells every window how the local AI features stand.
pub(crate) fn ai_status_changed(app: &AppHandle, status: &AiStatus) {
    if let Err(error) = app.emit(AI_STATUS_CHANGED, status) {
        tracing::warn!(%error, "could not announce the status of the AI features");
    }
}

/// Tells the widget that a copy was just recorded, so the magpie can react.
pub(crate) fn clip_recorded(app: &AppHandle) {
    if let Err(error) = app.emit(CLIP_RECORDED, ()) {
        tracing::warn!(%error, "could not announce a recorded copy");
    }
}
