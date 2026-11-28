use magpie_core::{ClipDetail, ClipId, ClipQuery, ClipSummary, Timestamp};
use tauri::{AppHandle, Manager, State};

use crate::error::CommandResult;
use crate::state::{ClipboardState, HistoryState};
use crate::{events, popup};

#[tauri::command]
pub(crate) async fn list_clips(
    history: State<'_, HistoryState>,
    query: ClipQuery,
) -> CommandResult<Vec<ClipSummary>> {
    Ok(history.lock().list(&query)?)
}

#[tauri::command]
pub(crate) async fn get_clip(
    history: State<'_, HistoryState>,
    id: ClipId,
) -> CommandResult<ClipDetail> {
    Ok(history.lock().detail(id)?)
}

/// Puts a clip back on the clipboard and hides the popup, ready to paste.
#[tauri::command]
pub(crate) async fn copy_clip(app: AppHandle, id: ClipId, plain_text: bool) -> CommandResult<()> {
    copy(&app, id, plain_text)?;
    popup::hide(&app);
    Ok(())
}

#[tauri::command]
pub(crate) async fn set_clip_pinned(app: AppHandle, id: ClipId, pinned: bool) -> CommandResult<()> {
    app.state::<HistoryState>().lock().set_pinned(id, pinned)?;
    events::history_changed(&app);
    Ok(())
}

#[tauri::command]
pub(crate) async fn delete_clip(app: AppHandle, id: ClipId) -> CommandResult<()> {
    app.state::<HistoryState>().lock().delete(id)?;
    events::history_changed(&app);
    Ok(())
}

/// Removes every clip that is not pinned, returning how many were removed.
#[tauri::command]
pub(crate) async fn clear_history(app: AppHandle) -> CommandResult<usize> {
    let removed = app.state::<HistoryState>().lock().clear()?;
    events::history_changed(&app);
    Ok(removed)
}

/// Writes a clip to the clipboard and moves it to the top of the history.
/// With `plain_text`, only its text is written, without formatting.
pub(crate) fn copy(app: &AppHandle, id: ClipId, plain_text: bool) -> CommandResult<()> {
    let history = app.state::<HistoryState>();
    let content = history.lock().content(id, plain_text)?;
    app.state::<ClipboardState>().lock().write(&content)?;
    history.lock().mark_copied(id, Timestamp::now())?;
    events::history_changed(app);
    Ok(())
}
