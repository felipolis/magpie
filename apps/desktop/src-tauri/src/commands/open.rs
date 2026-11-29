//! Opens what a clip points at: a web page, an email, a phone call, a map
//! or a file's folder, in the apps the system uses for them.
//!
//! Only these destinations are accepted, so a copied text can never make
//! Magpie start an arbitrary program.

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::error::{CommandError, CommandResult};
use crate::popup;

/// Schemes a clip may open: web pages, email and phone calls.
const OPENABLE_SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

#[tauri::command]
pub(crate) async fn open_url(app: AppHandle, url: String) -> CommandResult<()> {
    let parsed = Url::parse(&url).map_err(|_| CommandError::NotOpenable(url.clone()))?;
    if !OPENABLE_SCHEMES.contains(&parsed.scheme()) {
        return Err(CommandError::NotOpenable(url));
    }
    app.opener().open_url(parsed.as_str(), None::<&str>)?;
    popup::hide(&app);
    Ok(())
}

/// Shows a file or folder selected in the system's file manager.
#[tauri::command]
pub(crate) async fn reveal_path(app: AppHandle, path: String) -> CommandResult<()> {
    app.opener().reveal_item_in_dir(&path)?;
    popup::hide(&app);
    Ok(())
}
