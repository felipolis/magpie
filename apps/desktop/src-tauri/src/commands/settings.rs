use std::ops::RangeInclusive;
use std::sync::{Mutex, PoisonError};

use magpie_core::{
    DEFAULT_SHORTCUT, HISTORY_LIMIT_RANGE, RETENTION_DAYS_RANGE, SECRET_LIFETIME_MINUTES, Settings,
    SourceSummary, Timestamp,
};
use magpie_paste::Availability;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::error::CommandResult;
use crate::state::HistoryState;
use crate::{events, shortcut, theme, widget};

/// Saving settings reads them, changes them and writes them back: one at a
/// time, so two saves never undo each other.
static SAVING: Mutex<()> = Mutex::new(());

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
    /// Why Magpie cannot paste into other applications here, if it cannot.
    paste_unavailable: Option<&'static str>,
    /// How long secrets stay when they are forgotten soon.
    secret_lifetime_minutes: u32,
    /// Whether the history is encrypted on disk.
    history_encrypted: bool,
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
/// would leave Magpie without a working shortcut are never saved. Local AI
/// is left as it is: it is turned on and off by its own command, and the
/// window's copy may be older. So is the graphics card it uses.
#[tauri::command]
pub(crate) async fn update_settings(
    app: AppHandle,
    mut settings: Settings,
) -> CommandResult<SettingsView> {
    {
        let _saving = SAVING.lock().unwrap_or_else(PoisonError::into_inner);
        let current = app.state::<HistoryState>().lock().settings().clone();
        settings.local_ai = current.local_ai;
        settings.local_ai_gpu = current.local_ai_gpu;
        apply(&app, &settings)?;
    }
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
    change(app, |settings| settings.capture_paused = paused)
}

/// Shows or hides the magpie on the screen, as the tray and widget menus do.
pub(crate) fn set_widget_visible(app: &AppHandle, visible: bool) -> CommandResult<()> {
    change(app, |settings| settings.show_widget = visible)
}

/// Saves the current settings with one change, from outside the settings window.
pub(crate) fn change(app: &AppHandle, edit: impl FnOnce(&mut Settings)) -> CommandResult<()> {
    let _saving = SAVING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut settings = app.state::<HistoryState>().lock().settings().clone();
    edit(&mut settings);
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
    theme::apply(app, settings.theme);
    widget::sync(app, settings.show_widget)?;
    events::settings_changed(app, settings);
    // New retention limits may have removed clips.
    events::history_changed(app);
    Ok(())
}

fn view(app: &AppHandle) -> CommandResult<SettingsView> {
    let history = app.state::<HistoryState>();
    let settings = history.lock().settings().clone();
    Ok(SettingsView {
        launch_at_login: app.autolaunch().is_enabled()?,
        shortcut_registered: shortcut::is_registered(app, &settings.shortcut),
        settings,
        default_shortcut: DEFAULT_SHORTCUT,
        limits: SettingsLimits {
            history_limit: HISTORY_LIMIT_RANGE.into(),
            retention_days: RETENTION_DAYS_RANGE.into(),
        },
        paste_unavailable: match magpie_paste::availability() {
            Availability::Available => None,
            Availability::Unavailable(reason) => Some(reason),
        },
        secret_lifetime_minutes: SECRET_LIFETIME_MINUTES,
        history_encrypted: history.is_encrypted(),
    })
}
