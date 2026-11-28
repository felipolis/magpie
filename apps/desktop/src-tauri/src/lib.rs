//! The Magpie desktop app: the tray icon, the popup, the settings window,
//! and the commands their interfaces call.

mod assets;
mod capture;
mod commands;
mod error;
mod events;
mod popup;
mod retention;
mod settings_window;
mod shortcut;
mod state;
mod tray;

use magpie_core::History;
use tauri::{App, Manager};
use tracing_subscriber::EnvFilter;

use crate::state::{ClipboardState, HistoryState};

/// The history database, inside the app's data folder.
const DATABASE_FILE: &str = "history.sqlite3";
/// Log level when `RUST_LOG` is not set.
const DEFAULT_LOG_FILTER: &str = "info";

/// Starts Magpie and runs until the user quits.
///
/// # Errors
/// Fails when the app cannot start: the history cannot be opened, the
/// clipboard cannot be watched, or the window system refuses the tray.
pub fn run() -> tauri::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER)),
        )
        .init();

    tauri::Builder::default()
        // Must come first: a second launch only shows the running instance.
        .plugin(tauri_plugin_single_instance::init(
            |app, _arguments, _directory| {
                popup::show(app);
            },
        ))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(shortcut::plugin())
        .register_asynchronous_uri_scheme_protocol(assets::SCHEME, assets::handle)
        .invoke_handler(tauri::generate_handler![
            commands::history::list_clips,
            commands::history::get_clip,
            commands::history::copy_clip,
            commands::history::set_clip_pinned,
            commands::history::delete_clip,
            commands::history::clear_history,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::set_launch_at_login,
            commands::settings::list_sources,
            commands::windows::hide_popup,
            commands::windows::open_settings,
        ])
        .on_window_event(popup::on_window_event)
        .setup(|app| setup(app).map_err(Into::into))
        .run(tauri::generate_context!())
}

fn setup(app: &mut App) -> Result<(), error::SetupError> {
    // A tray app lives in the menu bar, not in the Dock.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    let history = History::open(&app.path().app_data_dir()?.join(DATABASE_FILE))?;
    let shortcut = history.settings().shortcut.clone();
    app.manage(HistoryState::new(history));
    app.manage(ClipboardState::new(capture::start(app.handle().clone())?));

    // Another application may own the shortcut; Magpie still runs, and the
    // settings window shows that the shortcut is not active.
    if let Err(error) = shortcut::register(app.handle(), &shortcut) {
        tracing::warn!(%error, %shortcut, "the global shortcut is not available");
    }
    tray::create(app.handle())?;
    retention::schedule(app.handle().clone());
    Ok(())
}
