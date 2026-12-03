//! The Magpie desktop app: the tray icon, the popup, the settings window,
//! and the commands their interfaces call.

mod ai;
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
mod theme;
mod tray;
mod updates;
mod vault;
mod widget;

use tauri::{App, Manager, RunEvent};
use tauri_plugin_window_state::StateFlags;
use tracing_subscriber::EnvFilter;

use crate::ai::AiState;
use crate::state::{ClipboardState, HistoryState, PasteState};
use crate::updates::UpdateState;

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
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(shortcut::plugin())
        .plugin(window_state_plugin())
        .register_asynchronous_uri_scheme_protocol(assets::SCHEME, assets::handle)
        .invoke_handler(tauri::generate_handler![
            commands::ai::get_ai_status,
            commands::ai::set_ai_enabled,
            commands::ai::set_ai_gpu,
            commands::ai::delete_ai_files,
            commands::ai::search_by_meaning,
            commands::ai::assist,
            commands::history::list_clips,
            commands::history::get_clip,
            commands::history::copy_clip,
            commands::history::paste_clip,
            commands::history::copy_text,
            commands::history::paste_text,
            commands::history::set_clip_pinned,
            commands::history::delete_clip,
            commands::history::clear_history,
            commands::open::open_url,
            commands::open::reveal_path,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::set_launch_at_login,
            commands::settings::list_sources,
            commands::updates::get_update,
            commands::updates::check_for_update,
            commands::updates::install_update,
            commands::windows::hide_popup,
            commands::windows::open_settings,
            commands::windows::toggle_popup,
            commands::windows::open_widget_menu,
        ])
        .on_window_event(popup::on_window_event)
        .setup(|app| setup(app).map_err(Into::into))
        .build(tauri::generate_context!())?
        .run(|app, event| {
            if let RunEvent::Exit = event {
                ai::stop(app);
            }
        });
    Ok(())
}

fn setup(app: &mut App) -> Result<(), error::SetupError> {
    // A tray app lives in the menu bar, not in the Dock.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    let data_folder = app.path().app_data_dir()?;
    let (history, encrypted) =
        vault::open_history(&app.config().identifier, &data_folder.join(DATABASE_FILE))?;
    let shortcut = history.settings().shortcut.clone();
    let show_widget = history.settings().show_widget;
    let theme = history.settings().theme;
    app.manage(HistoryState::new(history, encrypted));
    theme::apply(app.handle(), theme);
    app.manage(PasteState::default());
    app.manage(UpdateState::default());
    app.manage(AiState::new(
        &app.path().app_local_data_dir()?,
        &data_folder,
    ));
    app.manage(ClipboardState::new(capture::start(app.handle().clone())?));

    // Another application may own the shortcut; Magpie still runs, and the
    // settings window shows that the shortcut is not active.
    if let Err(error) = shortcut::register(app.handle(), &shortcut) {
        tracing::warn!(%error, %shortcut, "the global shortcut is not available");
    }
    tray::create(app.handle())?;
    widget::sync(app.handle(), show_widget)?;
    retention::schedule(app.handle().clone());
    updates::schedule(app.handle().clone());
    ai::start(app.handle());
    Ok(())
}

/// Remembers where the user left the widget. The popup places itself next
/// to the pointer and the settings window is centered, so only the widget's
/// position is saved, and the widget restores it itself once it exists.
fn window_state_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_window_state::Builder::default()
        .with_state_flags(StateFlags::POSITION)
        .with_denylist(&["popup", "settings"])
        .skip_initial_state(widget::LABEL)
        .build()
}
