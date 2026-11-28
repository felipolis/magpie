//! The global shortcut that toggles the popup from anywhere.

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Wry};
use tauri_plugin_global_shortcut::{Builder, GlobalShortcutExt, ShortcutState};

use crate::popup;

/// The plugin, toggling the popup whenever the registered shortcut is pressed.
pub(crate) fn plugin() -> TauriPlugin<Wry> {
    Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                popup::toggle(app);
            }
        })
        .build()
}

pub(crate) fn register(
    app: &AppHandle,
    accelerator: &str,
) -> Result<(), tauri_plugin_global_shortcut::Error> {
    app.global_shortcut().register(accelerator)
}

pub(crate) fn is_registered(app: &AppHandle, accelerator: &str) -> bool {
    app.global_shortcut().is_registered(accelerator)
}

/// Swaps the shortcut. If the new one cannot be registered, for example
/// because another application owns it, the previous one is restored.
pub(crate) fn replace(
    app: &AppHandle,
    previous: &str,
    next: &str,
) -> Result<(), tauri_plugin_global_shortcut::Error> {
    let shortcuts = app.global_shortcut();
    if shortcuts.is_registered(previous) {
        shortcuts.unregister(previous)?;
    }
    shortcuts.register(next).inspect_err(|_| {
        if let Err(error) = shortcuts.register(previous) {
            tracing::warn!(%error, "the previous shortcut could not be restored");
        }
    })
}
