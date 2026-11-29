//! Magpie's local AI, turned on and off as one: reading text in images,
//! search by meaning and the assistant, which rewrites texts and describes
//! images. Turning it on downloads what is missing (once) with one progress,
//! opens the models and lets the indexer work through the history. Turning
//! it off closes the models but keeps their files, so it comes back at once;
//! deleting the files frees the space and forgets what the models found.

mod indexer;
mod translations;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use magpie_ai::{Assistant, Embedder, ImageReader, Runtime};
use magpie_models::{Asset, Cleared, Feature, ModelStore, Progress, catalog, local_ai_features};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::commands;
use crate::error::{CommandError, CommandResult};
use crate::events;
use crate::state::HistoryState;
use translations::Translations;

pub(crate) use indexer::{MeaningMatches, search_by_meaning};

/// The folder for models, inside the app's local (not roaming) data folder:
/// gigabytes that must never travel with a roaming profile.
const MODELS_FOLDER: &str = "models";
/// Progress is announced once per this many percent.
const PROGRESS_STEP_PERCENT: u64 = 1;

/// Where local AI stands, as the settings window shows it.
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

/// What works right now, for the parts of the interface that use it.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Capabilities {
    image_text: bool,
    meaning: bool,
    assistant: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AiStatus {
    #[serde(flatten)]
    phase: Phase,
    /// What turning it on downloads at most, in bytes.
    download_size: u64,
    /// Whether every file it needs is already here.
    installed: bool,
    /// What its files take on disk now, in bytes.
    used_bytes: u64,
    /// Files in use when they were deleted, freed the next time Magpie starts.
    removal_pending: bool,
    ready: Capabilities,
    /// Why a part did not start, while the others work.
    problem: Option<String>,
}

#[derive(Debug)]
pub(crate) struct AiState {
    store: ModelStore,
    /// The models this computer runs, the assistant sized to its memory.
    features: [Feature; 3],
    /// Loaded once, the first time it is needed, and kept until exit.
    runtime: OnceLock<Runtime>,
    /// Each model behind a lock of its own, so reading a large image never
    /// holds up a search.
    reader: Mutex<Option<ImageReader>>,
    embedder: Mutex<Option<Embedder>>,
    /// The running assistant server, shared so no request holds the lock:
    /// the server answers several at once.
    assistant: Mutex<Option<Arc<Assistant>>>,
    /// Searches already translated to English.
    translations: Mutex<Translations>,
    phase: Mutex<Phase>,
    problem: Mutex<Option<String>>,
    /// Stops a download when local AI is turned off meanwhile.
    cancel: Mutex<Option<Arc<AtomicBool>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AiState {
    /// The state for this computer, its models kept in the local data
    /// folder. Models downloaded earlier into the roaming folder move there.
    pub(crate) fn new(local_folder: &Path, roaming_folder: &Path) -> Self {
        let models = local_folder.join(MODELS_FOLDER);
        let earlier = roaming_folder.join(MODELS_FOLDER);
        if earlier.is_dir() && !models.exists() {
            let moved =
                fs::create_dir_all(local_folder).and_then(|()| fs::rename(&earlier, &models));
            if let Err(error) = moved {
                tracing::warn!(%error, "models in the roaming folder could not be moved");
            }
        }
        let store = ModelStore::new(models);
        // Before any model loads: files that were in use when deleted go now.
        store.finish_clearing();
        Self {
            store,
            features: local_ai_features(),
            runtime: OnceLock::new(),
            reader: Mutex::default(),
            embedder: Mutex::default(),
            assistant: Mutex::default(),
            translations: Mutex::default(),
            phase: Mutex::new(Phase::Off),
            problem: Mutex::default(),
            cancel: Mutex::default(),
        }
    }

    pub(crate) fn reader(&self) -> MutexGuard<'_, Option<ImageReader>> {
        lock(&self.reader)
    }

    pub(crate) fn embedder(&self) -> MutexGuard<'_, Option<Embedder>> {
        lock(&self.embedder)
    }

    pub(crate) fn assistant(&self) -> Option<Arc<Assistant>> {
        lock(&self.assistant).clone()
    }

    /// Replaces the running assistant. The server of the one replaced stops
    /// once the requests it is answering end.
    fn set_assistant(&self, assistant: Option<Assistant>) {
        *lock(&self.assistant) = assistant.map(Arc::new);
    }

    /// The search in English, when the assistant is running and the search
    /// is not English already.
    pub(crate) fn english_search(&self, search: &str) -> Option<String> {
        let search = search.trim();
        let english = self.translation(search)?;
        (!english.is_empty() && english.to_lowercase() != search.to_lowercase()).then_some(english)
    }

    /// A search translated to English by the assistant, remembered after the
    /// first time.
    fn translation(&self, search: &str) -> Option<String> {
        if let Some(english) = lock(&self.translations).get(search) {
            return Some(english.to_owned());
        }
        let english = self
            .assistant()?
            .translate_search(search)
            .inspect_err(|error| tracing::warn!(%error, "a search could not be translated"))
            .ok()?;
        lock(&self.translations).insert(search.to_owned(), english.clone());
        Some(english)
    }

    /// Every file local AI needs on this computer, or `None` where a runtime
    /// does not exist for it.
    fn assets(&self) -> Option<Vec<Asset>> {
        unique_assets(&self.features)
    }

    pub(crate) fn status(&self) -> AiStatus {
        let assets = self.assets();
        let phase = if assets.is_none() {
            Phase::Unavailable
        } else {
            lock(&self.phase).clone()
        };
        AiStatus {
            phase,
            download_size: assets
                .as_ref()
                .map_or(0, |assets| assets.iter().map(|asset| asset.size).sum()),
            installed: assets
                .as_ref()
                .is_some_and(|assets| self.store.has_all(assets)),
            used_bytes: self.store.size(),
            removal_pending: self.store.clearing_pending(),
            ready: Capabilities {
                image_text: self.reader().is_some(),
                meaning: self.embedder().is_some(),
                assistant: self.assistant().is_some(),
            },
            problem: lock(&self.problem).clone(),
        }
    }
}

/// The files these features need, each once (they share runtimes), or
/// `None` when one has no runtime for this computer.
fn unique_assets(features: &[Feature]) -> Option<Vec<Asset>> {
    let mut assets = Vec::new();
    for feature in features {
        for asset in feature.assets()? {
            if !assets.contains(&asset) {
                assets.push(asset);
            }
        }
    }
    Some(assets)
}

/// Starts local AI if the settings have it on, e.g. at launch.
pub(crate) fn start(app: &AppHandle) {
    if app.state::<HistoryState>().lock().settings().local_ai {
        activate(app);
    }
    indexer::start(app.clone());
}

/// Turns local AI on or off, saving the choice.
pub(crate) fn set_enabled(app: &AppHandle, enabled: bool) -> CommandResult<()> {
    commands::settings::change(app, |settings| settings.local_ai = enabled)?;
    if enabled {
        activate(app);
    } else {
        deactivate(app);
    }
    Ok(())
}

/// Turns local AI off, deletes its files and forgets what it found.
pub(crate) fn delete_files(app: &AppHandle) -> CommandResult<()> {
    set_enabled(app, false)?;
    {
        let history_state = app.state::<HistoryState>();
        let mut history = history_state.lock();
        history.forget_image_text()?;
        history.forget_image_descriptions()?;
        history.forget_vectors()?;
    }
    // A runtime library loaded in this process cannot be deleted on Windows
    // until Magpie quits; the store then finishes on the next start.
    let cleared = app.state::<AiState>().store.clear();
    announce(app);
    events::history_changed(app);
    match cleared {
        Ok(Cleared::All | Cleared::OnNextStart) => Ok(()),
        Err(error) => Err(CommandError::Files(error.to_string())),
    }
}

/// Stops the assistant server as Magpie quits, where no job object ties it
/// to Magpie.
pub(crate) fn stop(app: &AppHandle) {
    app.state::<AiState>().set_assistant(None);
}

/// Rewrites a text as the instruction says, with the running assistant.
///
/// # Errors
/// Fails when the assistant is not ready or it fails.
pub(crate) fn assist(app: &AppHandle, instruction: &str, text: &str) -> CommandResult<String> {
    let state = app.state::<AiState>();
    let assistant = state.assistant().ok_or(CommandError::AssistantNotReady)?;
    Ok(assistant.rewrite(instruction, text)?)
}

/// Downloads what is missing and opens the models, on a thread of its own.
fn activate(app: &AppHandle) {
    let state = app.state::<AiState>();
    let Some(assets) = state.assets() else {
        return;
    };
    if matches!(
        *lock(&state.phase),
        Phase::Downloading { .. } | Phase::Loading | Phase::Ready
    ) {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    *lock(&state.cancel) = Some(Arc::clone(&cancel));
    *lock(&state.problem) = None;
    set_phase(app, Phase::Downloading { done: 0, total: 0 });
    let worker = app.clone();
    let spawned = thread::Builder::new()
        .name("magpie-ai".to_owned())
        .spawn(move || {
            let result = install_and_open(&worker, &assets, &cancel);
            let phase = match result {
                // Turned off meanwhile: deactivate already set the phase.
                _ if cancel.load(Ordering::Relaxed) => return,
                Ok(()) => Phase::Ready,
                Err(error) => {
                    tracing::error!(%error, "local AI could not start");
                    Phase::Failed { error }
                }
            };
            set_phase(&worker, phase);
        });
    if let Err(error) = spawned {
        set_phase(
            app,
            Phase::Failed {
                error: error.to_string(),
            },
        );
    }
}

/// Downloads everything with one progress, then opens each model. A part
/// that fails is reported while the others keep working; only when none
/// opens does local AI fail.
fn install_and_open(app: &AppHandle, assets: &[Asset], cancel: &AtomicBool) -> Result<(), String> {
    let state = app.state::<AiState>();
    let mut announced = None;
    state
        .store
        .install(
            assets,
            &mut |Progress { done, total }| {
                let step = done * 100 / total.max(1) / PROGRESS_STEP_PERCENT;
                if announced != Some(step) {
                    announced = Some(step);
                    set_phase(app, Phase::Downloading { done, total });
                }
            },
            cancel,
        )
        .map_err(|error| error.to_string())?;
    set_phase(app, Phase::Loading);
    let mut problems = Vec::new();
    for feature in state.features {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        if let Err(error) = open(&state, feature) {
            tracing::error!(%error, ?feature, "a part of local AI could not start");
            problems.push(error);
        }
    }
    if problems.len() == state.features.len() {
        return Err(problems.join(" "));
    }
    *lock(&state.problem) = (!problems.is_empty()).then(|| problems.join(" "));
    Ok(())
}

fn open(state: &AiState, feature: Feature) -> Result<(), String> {
    let path = |asset| state.store.path(&asset);
    match feature {
        Feature::ImageText => {
            let reader = ImageReader::open(
                runtime(state)?,
                &path(catalog::TEXT_DETECTOR),
                &path(catalog::TEXT_RECOGNIZER),
                &path(catalog::TEXT_DICTIONARY),
            )
            .map_err(|error| format!("Reading images: {error}."))?;
            *state.reader() = Some(reader);
        }
        Feature::Meaning => {
            let embedder = Embedder::open(
                runtime(state)?,
                &path(catalog::TEXT_ENCODER),
                &path(catalog::IMAGE_ENCODER),
                &path(catalog::TOKENIZER),
            )
            .map_err(|error| format!("Search by meaning: {error}."))?;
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
                .ok_or("The assistant is not available for this computer.")?;
            let assistant = Assistant::start(&server, &path(model), &path(projector))
                .map_err(|error| runtime_hint(&format!("The assistant: {error}")))?;
            state.set_assistant(Some(assistant));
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
        .ok_or("ONNX Runtime is not available for this computer.")?;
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

/// Stops a download in progress and closes the models; their files stay.
fn deactivate(app: &AppHandle) {
    let state = app.state::<AiState>();
    if let Some(cancel) = lock(&state.cancel).take() {
        cancel.store(true, Ordering::Relaxed);
    }
    *state.reader() = None;
    *state.embedder() = None;
    state.set_assistant(None);
    *lock(&state.problem) = None;
    set_phase(app, Phase::Off);
}

fn set_phase(app: &AppHandle, phase: Phase) {
    *lock(&app.state::<AiState>().phase) = phase;
    announce(app);
}

fn announce(app: &AppHandle) {
    events::ai_status_changed(app, &app.state::<AiState>().status());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_files_are_downloaded_once() {
        let features = [Feature::ImageText, Feature::Meaning, Feature::Assistant];
        let Some(assets) = unique_assets(&features) else {
            // No runtime for this computer: nothing to download.
            return;
        };
        let separately: usize = features
            .iter()
            .filter_map(|feature| feature.assets())
            .map(|assets| assets.len())
            .sum();
        // ImageText and Meaning share ONNX Runtime.
        assert_eq!(assets.len(), separately - 1);
    }
}
