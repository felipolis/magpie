//! The local AI features: reading text in images, search by meaning and
//! the assistant (which rewrites texts and describes images). Turning one
//! on downloads what it needs (once), loads its models and lets the indexer
//! work through the history; turning it off forgets what it found and
//! deletes its files.

mod indexer;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use magpie_ai::{Assistant, Embedder, ImageReader, Runtime};
use magpie_core::{AssistantChoice, Settings};
use magpie_models::{Feature, ModelStore, Progress, catalog};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::commands;
use crate::error::{CommandError, CommandResult};
use crate::events;
use crate::state::HistoryState;

pub(crate) use indexer::search_by_meaning;

/// The folder for models, inside the app's data folder.
const MODELS_FOLDER: &str = "models";
/// Progress is announced once per this many percent.
const PROGRESS_STEP_PERCENT: u64 = 1;

/// Where a feature stands, as the settings window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub(crate) enum Phase {
    Off,
    Downloading {
        done: u64,
        total: u64,
    },
    /// Downloaded; the models are being opened.
    Loading,
    Ready,
    Failed {
        error: String,
    },
    /// No runtime (ONNX Runtime or llama.cpp) exists for this computer.
    Unavailable,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeatureStatus {
    #[serde(flatten)]
    phase: Phase,
    /// What turning it on downloads, in bytes.
    download_size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AiStatus {
    image_text: FeatureStatus,
    meaning: FeatureStatus,
    assistant: FeatureStatus,
    assistant_light: FeatureStatus,
}

#[derive(Debug)]
pub(crate) struct AiState {
    store: ModelStore,
    /// Loaded once, the first time a feature needs it, and kept until exit.
    runtime: OnceLock<Runtime>,
    /// Each model is present while its feature is ready, behind a lock of
    /// its own, so reading a large image never holds up a search.
    reader: Mutex<Option<ImageReader>>,
    embedder: Mutex<Option<Embedder>>,
    /// The running assistant server, whichever model it serves.
    assistant: Mutex<Option<Assistant>>,
    phases: Mutex<HashMap<Feature, Phase>>,
    /// Stops the download of a feature that was turned off meanwhile.
    cancels: Mutex<HashMap<Feature, Arc<AtomicBool>>>,
}

impl AiState {
    pub(crate) fn new(data_folder: &Path) -> Self {
        Self {
            store: ModelStore::new(data_folder.join(MODELS_FOLDER)),
            runtime: OnceLock::new(),
            reader: Mutex::default(),
            embedder: Mutex::default(),
            assistant: Mutex::default(),
            phases: Mutex::default(),
            cancels: Mutex::default(),
        }
    }

    pub(crate) fn reader(&self) -> MutexGuard<'_, Option<ImageReader>> {
        self.reader.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn embedder(&self) -> MutexGuard<'_, Option<Embedder>> {
        self.embedder.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn assistant(&self) -> MutexGuard<'_, Option<Assistant>> {
        self.assistant
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn phases(&self) -> MutexGuard<'_, HashMap<Feature, Phase>> {
        self.phases.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn phase(&self, feature: Feature) -> Phase {
        if feature.assets().is_none() {
            return Phase::Unavailable;
        }
        self.phases().get(&feature).cloned().unwrap_or(Phase::Off)
    }

    pub(crate) fn status(&self) -> AiStatus {
        let status = |feature: Feature| FeatureStatus {
            phase: self.phase(feature),
            download_size: feature.download_size().unwrap_or_default(),
        };
        AiStatus {
            image_text: status(Feature::ImageText),
            meaning: status(Feature::Meaning),
            assistant: status(Feature::Assistant),
            assistant_light: status(Feature::AssistantLight),
        }
    }
}

/// Starts the features the settings have on, e.g. at launch.
pub(crate) fn start(app: &AppHandle) {
    let settings = app.state::<HistoryState>().lock().settings().clone();
    for feature in Feature::ALL {
        if is_on(&settings, feature) {
            activate(app, feature);
        }
    }
    indexer::start(app.clone());
}

/// Stops the assistant server as Magpie quits, where no job object ties it
/// to Magpie.
pub(crate) fn stop(app: &AppHandle) {
    *app.state::<AiState>().assistant() = None;
}

/// Turns a feature on or off, saving the choice. Turning on one assistant
/// model turns the other off.
pub(crate) fn set_enabled(app: &AppHandle, feature: Feature, enabled: bool) -> CommandResult<()> {
    commands::settings::change(app, |settings| choose(settings, feature, enabled))?;
    let settings = app.state::<HistoryState>().lock().settings().clone();
    let state = app.state::<AiState>();
    for other in Feature::ALL {
        let running = !matches!(state.phase(other), Phase::Off | Phase::Unavailable);
        if other != feature && running && !is_on(&settings, other) {
            deactivate(app, other)?;
        }
    }
    if enabled {
        activate(app, feature);
    } else {
        deactivate(app, feature)?;
    }
    Ok(())
}

fn choose(settings: &mut Settings, feature: Feature, enabled: bool) {
    let assistant = |choice| {
        if enabled {
            choice
        } else if settings.assistant == choice {
            AssistantChoice::Off
        } else {
            settings.assistant
        }
    };
    match feature {
        Feature::ImageText => settings.read_image_text = enabled,
        Feature::Meaning => settings.search_by_meaning = enabled,
        Feature::Assistant => settings.assistant = assistant(AssistantChoice::Standard),
        Feature::AssistantLight => settings.assistant = assistant(AssistantChoice::Light),
    }
}

fn is_on(settings: &Settings, feature: Feature) -> bool {
    match feature {
        Feature::ImageText => settings.read_image_text,
        Feature::Meaning => settings.search_by_meaning,
        Feature::Assistant => settings.assistant == AssistantChoice::Standard,
        Feature::AssistantLight => settings.assistant == AssistantChoice::Light,
    }
}

/// Rewrites a text as the instruction says, with the running assistant.
///
/// # Errors
/// Fails when no assistant is ready or it fails.
pub(crate) fn assist(app: &AppHandle, instruction: &str, text: &str) -> CommandResult<String> {
    let state = app.state::<AiState>();
    let assistant = state.assistant();
    let assistant = assistant.as_ref().ok_or(CommandError::AssistantNotReady)?;
    Ok(assistant.rewrite(instruction, text)?)
}

/// Downloads what is missing and opens the models, on a thread of its own.
fn activate(app: &AppHandle, feature: Feature) {
    let state = app.state::<AiState>();
    let Some(assets) = feature.assets() else {
        return;
    };
    if matches!(
        state.phase(feature),
        Phase::Downloading { .. } | Phase::Loading | Phase::Ready
    ) {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    state
        .cancels
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(feature, Arc::clone(&cancel));
    set_phase(app, feature, Phase::Downloading { done: 0, total: 0 });
    let worker = app.clone();
    let spawned = thread::Builder::new()
        .name(format!("magpie-ai-{feature:?}"))
        .spawn(move || {
            let phase = match install_and_open(&worker, feature, &assets, &cancel) {
                Ok(()) => Phase::Ready,
                Err(_) if cancel.load(Ordering::Relaxed) => Phase::Off,
                Err(error) => {
                    tracing::error!(%error, ?feature, "the feature could not start");
                    Phase::Failed { error }
                }
            };
            set_phase(&worker, feature, phase);
        });
    if let Err(error) = spawned {
        set_phase(
            app,
            feature,
            Phase::Failed {
                error: error.to_string(),
            },
        );
    }
}

fn install_and_open(
    app: &AppHandle,
    feature: Feature,
    assets: &[magpie_models::Asset],
    cancel: &AtomicBool,
) -> Result<(), String> {
    let state = app.state::<AiState>();
    let mut announced = None;
    state
        .store
        .install(
            assets,
            &mut |Progress { done, total }| {
                let percent = done * 100 / total.max(1);
                if announced != Some(percent / PROGRESS_STEP_PERCENT) {
                    announced = Some(percent / PROGRESS_STEP_PERCENT);
                    set_phase(app, feature, Phase::Downloading { done, total });
                }
            },
            cancel,
        )
        .map_err(|error| error.to_string())?;
    set_phase(app, feature, Phase::Loading);
    let path = |asset| state.store.path(&asset);
    match feature {
        Feature::ImageText => {
            let reader = ImageReader::open(
                runtime(&state)?,
                &path(catalog::TEXT_DETECTOR),
                &path(catalog::TEXT_RECOGNIZER),
                &path(catalog::TEXT_DICTIONARY),
            )
            .map_err(|error| error.to_string())?;
            *state.reader() = Some(reader);
        }
        Feature::Meaning => {
            let embedder = Embedder::open(
                runtime(&state)?,
                &path(catalog::TEXT_ENCODER),
                &path(catalog::IMAGE_ENCODER),
                &path(catalog::TOKENIZER),
            )
            .map_err(|error| error.to_string())?;
            *state.embedder() = Some(embedder);
        }
        Feature::Assistant | Feature::AssistantLight => {
            let (model, projector) = if feature == Feature::Assistant {
                (catalog::ASSISTANT_MODEL, catalog::ASSISTANT_PROJECTOR)
            } else {
                (
                    catalog::ASSISTANT_LIGHT_MODEL,
                    catalog::ASSISTANT_LIGHT_PROJECTOR,
                )
            };
            let server = catalog::LLAMA_SERVER
                .map(|asset| state.store.path(&asset))
                .ok_or("llama.cpp is not available for this computer")?;
            let assistant = Assistant::start(&server, &path(model), &path(projector))
                .map_err(|error| runtime_hint(&error.to_string()))?;
            *state.assistant() = Some(assistant);
        }
    }
    Ok(())
}

/// The loaded runtime, loading it the first time.
fn runtime(state: &AiState) -> Result<&Runtime, String> {
    if let Some(runtime) = state.runtime.get() {
        return Ok(runtime);
    }
    let library = catalog::RUNTIME
        .map(|asset| state.store.path(&asset))
        .ok_or("ONNX Runtime is not available for this computer")?;
    let runtime = Runtime::load(&library).map_err(|error| runtime_hint(&error.to_string()))?;
    Ok(state.runtime.get_or_init(|| runtime))
}

/// Windows needs the Visual C++ runtime for ONNX Runtime and llama.cpp;
/// say so when they will not start.
fn runtime_hint(error: &str) -> String {
    if cfg!(target_os = "windows") {
        format!(
            "{error}. If this keeps happening, install the Microsoft Visual C++ Redistributable."
        )
    } else {
        error.to_owned()
    }
}

/// Closes the feature's models, forgets what it found and deletes its files,
/// keeping those the other feature still needs.
fn deactivate(app: &AppHandle, feature: Feature) -> CommandResult<()> {
    let state = app.state::<AiState>();
    if let Some(cancel) = state
        .cancels
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&feature)
    {
        cancel.store(true, Ordering::Relaxed);
    }
    match feature {
        Feature::ImageText => *state.reader() = None,
        Feature::Meaning => *state.embedder() = None,
        // Dropping the assistant stops its server.
        Feature::Assistant | Feature::AssistantLight => *state.assistant() = None,
    }
    let settings = app.state::<HistoryState>().lock().settings().clone();
    {
        let history_state = app.state::<HistoryState>();
        let mut history = history_state.lock();
        match feature {
            Feature::ImageText => history.forget_image_text()?,
            Feature::Meaning => history.forget_vectors()?,
            // Descriptions stay while the other model takes over.
            Feature::Assistant | Feature::AssistantLight => {
                if settings.assistant == AssistantChoice::Off {
                    history.forget_image_descriptions()?;
                }
            }
        }
    }
    let keep: Vec<_> = Feature::ALL
        .into_iter()
        .filter(|&other| other != feature && is_on(&settings, other))
        .filter_map(Feature::assets)
        .flatten()
        .collect();
    if let Some(assets) = feature.assets()
        && let Err(error) = state.store.remove(&assets, &keep)
    {
        tracing::warn!(%error, ?feature, "the feature's files could not all be deleted");
    }
    set_phase(app, feature, Phase::Off);
    events::history_changed(app);
    Ok(())
}

fn set_phase(app: &AppHandle, feature: Feature, phase: Phase) {
    let state = app.state::<AiState>();
    state.phases().insert(feature, phase);
    events::ai_status_changed(app, &state.status());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(start: AssistantChoice, feature: Feature, enabled: bool) -> AssistantChoice {
        let mut settings = Settings {
            assistant: start,
            ..Settings::default()
        };
        choose(&mut settings, feature, enabled);
        settings.assistant
    }

    #[test]
    fn turning_on_one_assistant_model_replaces_the_other() {
        assert_eq!(
            chosen(AssistantChoice::Light, Feature::Assistant, true),
            AssistantChoice::Standard
        );
        assert_eq!(
            chosen(AssistantChoice::Standard, Feature::AssistantLight, true),
            AssistantChoice::Light
        );
    }

    #[test]
    fn turning_off_the_other_model_keeps_the_one_that_is_on() {
        assert_eq!(
            chosen(AssistantChoice::Standard, Feature::AssistantLight, false),
            AssistantChoice::Standard
        );
        assert_eq!(
            chosen(AssistantChoice::Standard, Feature::Assistant, false),
            AssistantChoice::Off
        );
    }

    #[test]
    fn each_feature_has_its_own_switch() {
        let mut settings = Settings::default();
        choose(&mut settings, Feature::Meaning, true);
        assert!(is_on(&settings, Feature::Meaning));
        assert!(!is_on(&settings, Feature::ImageText));
        assert!(!is_on(&settings, Feature::Assistant));
    }
}
