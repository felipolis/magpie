use serde::{Serialize, Serializer};

/// A failed command. The interface receives the message as the rejection
/// reason of its `invoke` call.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CommandError {
    #[error(transparent)]
    History(#[from] magpie_core::Error),

    #[error(transparent)]
    Clipboard(#[from] magpie_clipboard::Error),

    #[error("the shortcut could not be registered: {0}")]
    Shortcut(#[from] tauri_plugin_global_shortcut::Error),

    #[error("launch at login could not be changed: {0}")]
    Autostart(#[from] tauri_plugin_autostart::Error),

    #[error(transparent)]
    Window(#[from] tauri::Error),

    #[error("it could not be opened: {0}")]
    Open(#[from] tauri_plugin_opener::Error),

    #[error("only web pages, email and phone links can be opened, not {0}")]
    NotOpenable(String),

    #[error("the update failed: {0}")]
    Update(#[from] tauri_plugin_updater::Error),

    #[error("there is no newer version to install")]
    NoUpdate,

    #[error(transparent)]
    Ai(#[from] magpie_ai::Error),

    #[error("the assistant is not ready yet")]
    AssistantNotReady,

    #[error("the AI files could not all be deleted: {0}")]
    Files(String),
}

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub(crate) type CommandResult<T> = Result<T, CommandError>;

/// Reasons Magpie cannot start.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SetupError {
    #[error("the history could not be opened: {0}")]
    History(#[from] magpie_core::Error),

    #[error("the history is encrypted and its key cannot be read: {0}")]
    Locked(crate::vault::VaultError),

    #[error("the unreadable history could not be set aside: {0}")]
    SetAside(#[from] std::io::Error),

    #[error("the clipboard cannot be watched: {0}")]
    Clipboard(#[from] magpie_clipboard::Error),

    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}
