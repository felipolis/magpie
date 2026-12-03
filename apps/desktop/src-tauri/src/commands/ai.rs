//! Magpie's local AI, as the settings window and the popup use it.

use magpie_core::ClipFilter;
use tauri::{AppHandle, Manager};

use crate::ai::{self, AiState, AiStatus};
use crate::error::CommandResult;

/// Where local AI stands. Off the async runtime: reading the state waits for a
/// model in use, such as the text reader in the middle of an image.
#[tauri::command]
pub(crate) async fn get_ai_status(app: AppHandle) -> CommandResult<AiStatus> {
    off_runtime(move || Ok(app.state::<AiState>().status())).await
}

/// Turns local AI on (downloading what it needs once) or off (keeping its
/// files for next time).
#[tauri::command]
pub(crate) async fn set_ai_enabled(app: AppHandle, enabled: bool) -> CommandResult<AiStatus> {
    off_runtime(move || {
        ai::set_enabled(&app, enabled)?;
        Ok(app.state::<AiState>().status())
    })
    .await
}

/// Lets the assistant use the graphics card or not.
#[tauri::command]
pub(crate) async fn set_ai_gpu(app: AppHandle, enabled: bool) -> CommandResult<AiStatus> {
    off_runtime(move || {
        ai::set_gpu(&app, enabled)?;
        Ok(app.state::<AiState>().status())
    })
    .await
}

/// Turns local AI off and deletes its files, freeing the space.
#[tauri::command]
pub(crate) async fn delete_ai_files(app: AppHandle) -> CommandResult<AiStatus> {
    off_runtime(move || {
        ai::delete_files(&app)?;
        Ok(app.state::<AiState>().status())
    })
    .await
}

/// A text rewritten by the assistant as the instruction says.
#[tauri::command]
pub(crate) async fn assist(
    app: AppHandle,
    instruction: String,
    text: String,
) -> CommandResult<String> {
    off_runtime(move || ai::assist(&app, &instruction, &text)).await
}

/// What a search finds through its English translation and by meaning.
#[tauri::command]
pub(crate) async fn search_by_meaning(
    app: AppHandle,
    search: String,
    filter: ClipFilter,
) -> CommandResult<ai::MeaningMatches> {
    off_runtime(move || ai::search_by_meaning(&app, &search, filter)).await
}

/// Runs model work on a blocking thread: inference takes a while, and the
/// assistant's blocking HTTP client must never run, or be dropped, on the
/// async runtime.
async fn off_runtime<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(work).await?
}
