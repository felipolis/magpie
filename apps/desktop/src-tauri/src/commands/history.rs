use std::sync::Arc;

use magpie_core::{
    Capture, ClipDetail, ClipId, ClipQuery, ClipSummary, ClipboardContent, Timestamp,
};
use tauri::{AppHandle, Manager, State};

use crate::error::CommandResult;
use crate::state::{ClipboardState, HistoryState, PasteState};
use crate::{capture, events, popup};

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

/// Puts a clip on the clipboard and pastes it into the application the user
/// was in when the popup opened. If pasting is not possible, the clip is
/// still on the clipboard for the user to paste.
#[tauri::command]
pub(crate) async fn paste_clip(app: AppHandle, id: ClipId, plain_text: bool) -> CommandResult<()> {
    copy(&app, id, plain_text)?;
    paste_into_previous_app(&app).await
}

/// Puts a text prepared in the popup on the clipboard: an edited clip or
/// what an action made of one.
#[tauri::command]
pub(crate) async fn copy_text(app: AppHandle, text: String) -> CommandResult<()> {
    write_text(&app, text)?;
    popup::hide(&app);
    Ok(())
}

/// Puts a text prepared in the popup on the clipboard and pastes it into
/// the application the user was in.
#[tauri::command]
pub(crate) async fn paste_text(app: AppHandle, text: String) -> CommandResult<()> {
    write_text(&app, text)?;
    paste_into_previous_app(&app).await
}

/// Writes a prepared text and records it like any copy: the watcher skips
/// Magpie's own writes, and a new text belongs in the history.
fn write_text(app: &AppHandle, text: String) -> CommandResult<()> {
    let content = ClipboardContent::plain_text(text);
    app.state::<ClipboardState>().lock().write(&content)?;
    capture::record(
        app,
        Capture {
            content,
            source: None,
        },
    );
    Ok(())
}

/// Pastes what is on the clipboard into the application the user was in
/// when the popup opened. If pasting is not possible, it stays on the
/// clipboard for the user to paste.
async fn paste_into_previous_app(app: &AppHandle) -> CommandResult<()> {
    let target = app.state::<PasteState>().take().map(Arc::new);
    // Focus can only be handed over from the thread whose window is in
    // front: the main thread, which owns the popup.
    if let Some(target) = target.clone() {
        app.run_on_main_thread(move || target.focus())?;
    }
    // Waiting for focus and released keys blocks: keep it off the async
    // runtime's threads.
    let pasted =
        tauri::async_runtime::spawn_blocking(move || magpie_paste::paste_into(target.as_deref()))
            .await;
    match pasted {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "the clip was copied but not pasted"),
        Err(error) => tracing::error!(%error, "the paste task failed"),
    }
    // Giving focus back usually hides the popup already; this covers a paste
    // that never left it.
    popup::hide(app);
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
