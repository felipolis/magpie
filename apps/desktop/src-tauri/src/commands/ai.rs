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
}

impl From<AiFeature> for Feature {
    fn from(feature: AiFeature) -> Self {
        match feature {
            AiFeature::ImageText => Self::ImageText,
            AiFeature::Meaning => Self::Meaning,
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
    ai::set_enabled(&app, feature.into(), enabled)?;
    Ok(app.state::<AiState>().status())
}

/// Clips related by meaning to a search, best first.
#[tauri::command]
pub(crate) async fn search_by_meaning(
    app: AppHandle,
    search: String,
    filter: ClipFilter,
) -> CommandResult<Vec<ClipSummary>> {
    ai::search_by_meaning(&app, &search, filter)
}
