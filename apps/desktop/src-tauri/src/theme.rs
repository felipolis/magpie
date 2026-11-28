//! The theme of what the system draws for Magpie: title bars and menus. The
//! interfaces style themselves from the same setting.

use magpie_core::Theme;
use tauri::AppHandle;

/// Makes title bars and menus follow the user's choice, in every window
/// open now and every window opened later.
pub(crate) fn apply(app: &AppHandle, theme: Theme) {
    app.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}
