use tauri::AppHandle;

use crate::error::CommandResult;
use crate::{popup, settings_window, widget};

#[tauri::command]
pub(crate) async fn hide_popup(app: AppHandle) {
    popup::hide(&app);
}

#[tauri::command]
pub(crate) async fn open_settings(app: AppHandle) -> CommandResult<()> {
    popup::hide(&app);
    Ok(settings_window::open(&app)?)
}

/// Opens the popup from the widget, or closes it when it is already open.
#[tauri::command]
pub(crate) async fn toggle_popup(app: AppHandle) {
    popup::toggle(&app);
}

#[tauri::command]
pub(crate) async fn open_widget_menu(app: AppHandle) -> CommandResult<()> {
    Ok(widget::open_menu(&app)?)
}
