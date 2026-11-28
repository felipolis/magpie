//! Newer versions of Magpie, as the settings window and the popup see them.

use tauri::{AppHandle, Manager};

use crate::error::CommandResult;
use crate::updates::{self, AvailableUpdate, UpdateState};

/// The newer version found so far, if any.
#[tauri::command]
pub(crate) async fn get_update(app: AppHandle) -> Option<AvailableUpdate> {
    app.state::<UpdateState>().available()
}

/// Looks for a newer version now, whatever the settings say.
#[tauri::command]
pub(crate) async fn check_for_update(app: AppHandle) -> CommandResult<Option<AvailableUpdate>> {
    updates::check(&app).await
}

/// Installs the newer version and restarts Magpie into it.
#[tauri::command]
pub(crate) async fn install_update(app: AppHandle) -> CommandResult<()> {
    updates::install(&app).await
}
