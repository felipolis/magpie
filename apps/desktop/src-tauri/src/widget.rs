//! The magpie on the screen: a small, transparent window that floats above
//! the others and never takes keyboard focus.
//!
//! Because clicking it leaves the focus where it was, the popup it opens
//! remembers the app the user was typing in, and a picked clip is pasted
//! there. Its position is remembered between launches.

use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder, Wry,
};
use tauri_plugin_window_state::{StateFlags, WindowExt};

use crate::{commands, popup, settings_window};

/// Matches the label the window-state plugin is told to remember.
pub(crate) const LABEL: &str = "widget";
/// The page Vite builds for this window.
const PAGE: &str = "widget.html";
const TITLE: &str = "Magpie";
/// Logical size of the square window the bird stands in. Windows widens any
/// window narrower than its minimum tracking width, 136 logical pixels, so a
/// smaller square would turn into a wider, partly invisible rectangle.
const SIZE: f64 = 136.0;
/// Space between the widget and the screen edges where it first appears.
const SCREEN_MARGIN: f64 = 32.0;

/// Ids in this menu start with `widget:`; Tauri also hands this window the
/// events of other menus, which it ignores.
const MENU_OPEN: &str = "widget:open";
const MENU_HIDE: &str = "widget:hide";
const MENU_SETTINGS: &str = "widget:settings";
const MENU_QUIT: &str = "widget:quit";

/// Creates or removes the widget to match the user's setting. Hiding closes
/// the window, so an existing widget is always on screen already.
pub(crate) fn sync(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    match (visible, app.get_webview_window(LABEL)) {
        (true, None) => create(app),
        (false, Some(window)) => window.close(),
        (true, Some(_)) | (false, None) => Ok(()),
    }
}

/// Shows the widget's menu at the pointer.
pub(crate) fn open_menu(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, MENU_OPEN, "Open Magpie", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, MENU_HIDE, "Hide the magpie", true, None::<&str>)?,
            &MenuItem::with_id(app, MENU_SETTINGS, "Settings…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, MENU_QUIT, "Quit Magpie", true, None::<&str>)?,
        ],
    )?;
    window.popup_menu(&menu)
}

/// Creates the widget already visible. Showing a window later activates it
/// and takes the keyboard from the user's app; only the first show, as the
/// window is created, honours `focused(false)`.
fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(PAGE.into()))
        .title(TITLE)
        .inner_size(SIZE, SIZE)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        // Clicking the bird must leave the keyboard where the user was typing.
        .focusable(false)
        .focused(false)
        .build()?;
    // The transparent page has not painted yet, so these moves are never
    // seen. A remembered position, when there is one, wins over the corner.
    if let Some(corner) = corner(app)? {
        window.set_position(corner)?;
    }
    if let Err(error) = window.restore_state(StateFlags::POSITION) {
        tracing::warn!(%error, "the widget's position could not be restored");
    }
    window.on_menu_event({
        let app = app.clone();
        move |_window, event| on_menu_event(&app, &event)
    });
    Ok(())
}

/// The bottom-right corner of the main screen's work area, where the widget
/// first appears.
fn corner(app: &AppHandle) -> tauri::Result<Option<LogicalPosition<f64>>> {
    let Some(monitor) = app.primary_monitor()? else {
        return Ok(None);
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let origin = area.position.to_logical::<f64>(scale);
    let size: LogicalSize<f64> = area.size.to_logical(scale);
    Ok(Some(LogicalPosition::new(
        origin.x + size.width - SIZE - SCREEN_MARGIN,
        origin.y + size.height - SIZE - SCREEN_MARGIN,
    )))
}

fn on_menu_event(app: &AppHandle<Wry>, event: &MenuEvent) {
    let result = match event.id().as_ref() {
        MENU_OPEN => {
            popup::show(app);
            Ok(())
        }
        MENU_HIDE => commands::settings::set_widget_visible(app, false),
        MENU_SETTINGS => settings_window::open(app).map_err(Into::into),
        MENU_QUIT => {
            app.exit(0);
            Ok(())
        }
        _ => Ok(()),
    };
    if let Err(error) = result {
        tracing::error!(%error, "the widget menu action failed");
    }
}
