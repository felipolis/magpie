//! The settings window, created on demand and reused while open.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "settings";
/// The page Vite builds for this window.
const PAGE: &str = "settings.html";
const TITLE: &str = "Magpie Settings";
/// Logical size: wide enough for two-column rows, tall enough for most pages.
const WIDTH: f64 = 760.0;
const HEIGHT: f64 = 760.0;
const MIN_WIDTH: f64 = 620.0;
const MIN_HEIGHT: f64 = 480.0;

pub(crate) fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(PAGE.into()))
        .title(TITLE)
        .inner_size(WIDTH, HEIGHT)
        .min_inner_size(MIN_WIDTH, MIN_HEIGHT)
        .center()
        .focused(true)
        .build()?;
    Ok(())
}
