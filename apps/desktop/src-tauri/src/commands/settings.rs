use std::ops::RangeInclusive;

use magpie_core::{
    DEFAULT_SHORTCUT, HISTORY_LIMIT_RANGE, RETENTION_DAYS_RANGE, Settings, SourceSummary, Timestamp,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::error::CommandResult;
use crate::state::HistoryState;
use crate::{events, shortcut};

/// The settings with everything the settings window needs to edit them.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SettingsView {
    settings: Settings,
    /// Whether the operating system starts Magpie at login.
    launch_at_login: bool,
    /// Whether the shortcut is active; another app may have taken it.
    shortcut_registered: bool,
    default_shortcut: &'static str,
    limits: SettingsLimits,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsLimits {
    history_limit: Limit,
    retention_days: Limit,
}

#[derive(Debug, Serialize)]
struct Limit {
    min: u32,
    max: u32,
}

impl From<RangeInclusive<u32>> for Limit {
    fn from(range: RangeInclusive<u32>) -> Self {
        Self {
            min: *range.start(),
            max: *range.end(),
        }
    }
}

#[tauri::command]
pub(crate) async fn get_settings(app: AppHandle) -> CommandResult<SettingsView> {
    view(&app)
}

/// Saves new settings. A new shortcut is registered first, so settings that
/// would leave Magpie without a working shortcut are never saved.
#[tauri::command]
pub(crate) async fn update_settings(
    app: AppHandle,
    settings: Settings,
) -> CommandResult<SettingsView> {
    apply(&app, &settings)?;
    view(&app)
}

#[tauri::command]
pub(crate) async fn set_launch_at_login(
    app: AppHandle,
    enabled: bool,
) -> CommandResult<SettingsView> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()?;
    } else {
        launcher.disable()?;
    }
    view(&app)
}

/// Applications seen in the history, to choose which ones to ignore.
#[tauri::command]
pub(crate) async fn list_sources(
    history: State<'_, HistoryState>,
) -> CommandResult<Vec<SourceSummary>> {
    Ok(history.lock().sources()?)
}

/// Pauses or resumes recording, as the tray menu does.
pub(crate) fn set_capture_paused(app: &AppHandle, paused: bool) -> CommandResult<()> {
    let settings = Settings {
        capture_paused: paused,
        ..app.state::<HistoryState>().lock().settings().clone()
    };
    apply(app, &settings)
}

fn apply(app: &AppHandle, settings: &Settings) -> CommandResult<()> {
    settings.validate()?;
    let history = app.state::<HistoryState>();
    let previous = history.lock().settings().shortcut.clone();
    let shortcut_changed = previous != settings.shortcut;
    if shortcut_changed {
        shortcut::replace(app, &previous, &settings.shortcut)?;
    }
    let saved = history
        .lock()
        .update_settings(settings.clone(), Timestamp::now());
    if let Err(error) = saved {
        if shortcut_changed
            && let Err(restore_error) = shortcut::replace(app, &settings.shortcut, &previous)
        {
            tracing::warn!(%restore_error, "the previous shortcut could not be restored");
        }
        return Err(error.into());
    }
    events::settings_changed(app, settings);
    // New retention limits may have removed clips.
    events::history_changed(app);
    Ok(())
}

fn view(app: &AppHandle) -> CommandResult<SettingsView> {
    let settings = app.state::<HistoryState>().lock().settings().clone();
    Ok(SettingsView {
        launch_at_login: app.autolaunch().is_enabled()?,
        shortcut_registered: shortcut::is_registered(app, &settings.shortcut),
        settings,
        default_shortcut: DEFAULT_SHORTCUT,
        limits: SettingsLimits {
            history_limit: HISTORY_LIMIT_RANGE.into(),
            retention_days: RETENTION_DAYS_RANGE.into(),
        },
    })
}
