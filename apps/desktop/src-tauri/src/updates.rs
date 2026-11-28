//! New versions of Magpie: looked for in the background on GitHub Releases,
//! announced in the popup, the settings window and the tray, and installed
//! only when the user asks.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::{CommandError, CommandResult};
use crate::events;
use crate::state::HistoryState;

/// The first look waits, so it never slows down starting at login.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(30);
/// Releases are rare; a few looks a day are plenty.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const THREAD_NAME: &str = "magpie-updates";

/// A newer version, as the interface shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AvailableUpdate {
    pub(crate) version: String,
    /// The release notes, when the release has any.
    notes: Option<String>,
}

impl From<&Update> for AvailableUpdate {
    fn from(update: &Update) -> Self {
        Self {
            version: update.version.clone(),
            notes: update.body.clone(),
        }
    }
}

/// The newer version found by the last check, ready to install.
#[derive(Default)]
pub(crate) struct UpdateState(Mutex<Option<Update>>);

impl UpdateState {
    fn lock(&self) -> MutexGuard<'_, Option<Update>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn available(&self) -> Option<AvailableUpdate> {
        self.lock().as_ref().map(AvailableUpdate::from)
    }
}

/// Starts a background thread that looks for a newer version now and then,
/// unless the user turned that off.
pub(crate) fn schedule(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            thread::sleep(FIRST_CHECK_DELAY);
            loop {
                let enabled = app
                    .state::<HistoryState>()
                    .lock()
                    .settings()
                    .check_for_updates;
                if enabled && let Err(error) = tauri::async_runtime::block_on(check(&app)) {
                    tracing::warn!(%error, "could not look for a newer version");
                }
                thread::sleep(CHECK_INTERVAL);
            }
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "newer versions will only be found when the user looks");
    }
}

/// Looks for a newer version and announces it when there is one.
///
/// # Errors
/// Fails when the release server cannot be reached or answers with
/// something that is not a valid, signed release.
pub(crate) async fn check(app: &AppHandle) -> CommandResult<Option<AvailableUpdate>> {
    let found = app.updater()?.check().await?;
    let available = found.as_ref().map(AvailableUpdate::from);
    *app.state::<UpdateState>().lock() = found;
    if let Some(update) = &available {
        tracing::info!(version = update.version, "a newer version is available");
        events::update_available(app, update);
    }
    Ok(available)
}

/// Downloads and installs the newer version found earlier, then starts it.
/// On Windows the installer closes Magpie itself while it runs.
///
/// # Errors
/// Fails when no newer version was found, or when it cannot be downloaded
/// or its signature does not match.
pub(crate) async fn install(app: &AppHandle) -> CommandResult<()> {
    let update = app.state::<UpdateState>().lock().clone();
    let Some(update) = update else {
        return Err(CommandError::NoUpdate);
    };
    update.download_and_install(|_, _| {}, || {}).await?;
    app.restart()
}
