use tauri::AppHandle;

use crate::error::CommandResult;
use crate::{popup, settings_window};

#[tauri::command]
pub(crate) async fn hide_popup(app: AppHandle) {
    popup::hide(&app);
}

#[tauri::command]
pub(crate) async fn open_settings(app: AppHandle) -> CommandResult<()> {
    popup::hide(&app);
    Ok(settings_window::open(&app)?)
}
