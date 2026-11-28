//! The local AI features, as the settings window and the popup use them.

use magpie_core::{ClipFilter, ClipSummary};
use magpie_models::Feature;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::ai::{self, AiState, AiStatus};
use crate::error::CommandResult;

/// A feature, as the interface names it.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum AiFeature {
    ImageText,
    Meaning,
    Assistant,
    AssistantLight,
}

impl From<AiFeature> for Feature {
    fn from(feature: AiFeature) -> Self {
        match feature {
            AiFeature::ImageText => Self::ImageText,
            AiFeature::Meaning => Self::Meaning,
            AiFeature::Assistant => Self::Assistant,
            AiFeature::AssistantLight => Self::AssistantLight,
        }
    }
}

#[tauri::command]
pub(crate) async fn get_ai_status(app: AppHandle) -> AiStatus {
    app.state::<AiState>().status()
}

/// Turns a feature on (downloading what it needs) or off (deleting it).
#[tauri::command]
pub(crate) async fn set_ai_feature(
    app: AppHandle,
    feature: AiFeature,
    enabled: bool,
) -> CommandResult<AiStatus> {
    off_runtime(move || {
        ai::set_enabled(&app, feature.into(), enabled)?;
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

/// Clips related by meaning to a search, best first.
#[tauri::command]
pub(crate) async fn search_by_meaning(
    app: AppHandle,
    search: String,
    filter: ClipFilter,
) -> CommandResult<Vec<ClipSummary>> {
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
