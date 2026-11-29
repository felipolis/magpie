//! Works through the history in the background: reads the text of images,
//! describes them and makes the vectors of clips, newest first, a few at a
//! time, so new copies are indexed within seconds and the old ones follow.

use std::thread;
use std::time::Duration;

use magpie_ai::EMBEDDING_MODEL;
use magpie_core::{ClipFilter, ClipId, ClipSummary, Relevance, VectorInput};
use tauri::{AppHandle, Manager};

use super::AiState;
use crate::error::{CommandError, CommandResult};
use crate::events;
use crate::state::HistoryState;

/// Clips taken from the history at a time.
const BATCH: u32 = 8;
/// Images described at a time: a description takes seconds, and a rewrite
/// the user asked for waits behind it.
const DESCRIPTION_BATCH: u32 = 1;
/// How long the indexer rests when there is nothing to do.
const IDLE: Duration = Duration::from_secs(3);
const THREAD_NAME: &str = "magpie-indexer";

/// At most this many clips are offered as related by meaning.
const MEANING_LIMIT: usize = 20;
/// When a clip is related to a search. Measured on `EmbeddingGemma` 2:
/// unrelated texts score about 0.65 against a query, while matches stand
/// well above the rest of the history. A query scores images about 0.03
/// lower than texts on average (a ship screenshot: 0.72 for "navio", while
/// the texts averaged 0.66), so images get that back before comparing.
const RELEVANCE: Relevance = Relevance {
    min_similarity: 0.6,
    min_standout: 2.0,
    image_offset: 0.03,
};

pub(super) fn start(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            loop {
                let read = read_images(&app);
                let described = describe_images(&app);
                let embedded = embed_clips(&app);
                if read + described > 0 {
                    // Images are now found by their text and description.
                    events::history_changed(&app);
                }
                if read + described + embedded == 0 {
                    thread::sleep(IDLE);
                }
            }
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "clips will not be indexed");
    }
}

/// Reads a batch of images, returning how many were read.
fn read_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    if state.reader().is_none() {
        return 0;
    }
    let pending = app.state::<HistoryState>().lock().unread_images(BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "images to read could not be listed");
        Vec::new()
    });
    for &id in &pending {
        let text = image_of(app, id).and_then(|image| {
            let mut reader = state.reader();
            let reader = reader.as_mut()?;
            reader
                .read(&image)
                .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be read"))
                .ok()
        });
        // An image that fails is stored as empty, so it is not tried again.
        let saved = app
            .state::<HistoryState>()
            .lock()
            .set_image_text(id, text.as_deref().unwrap_or_default());
        if let Err(error) = saved {
            tracing::error!(%error, %id, "the text of an image could not be saved");
        }
    }
    pending.len()
}

/// Describes a few images with the assistant, returning how many.
fn describe_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    if state.assistant().is_none() {
        return 0;
    }
    let pending = app
        .state::<HistoryState>()
        .lock()
        .undescribed_images(DESCRIPTION_BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "images to describe could not be listed");
        Vec::new()
    });
    for &id in &pending {
        let description = image_of(app, id).and_then(|image| {
            let assistant = state.assistant();
            assistant
                .as_ref()?
                .describe(&image)
                .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be described"))
                .ok()
        });
        // An image that fails is stored as described, so it is not tried again.
        let saved = app
            .state::<HistoryState>()
            .lock()
            .set_image_description(id, description.as_deref().unwrap_or_default());
        if let Err(error) = saved {
            tracing::error!(%error, %id, "the description of an image could not be saved");
        }
    }
    pending.len()
}

/// Makes the vectors of a batch of clips, returning how many were made.
fn embed_clips(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    if state.embedder().is_none() {
        return 0;
    }
    let pending = app
        .state::<HistoryState>()
        .lock()
        .without_vector(EMBEDDING_MODEL, BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "clips to embed could not be listed");
        Vec::new()
    });
    for (id, input) in &pending {
        let vector = {
            let mut embedder = state.embedder();
            let Some(embedder) = embedder.as_mut() else {
                return 0;
            };
            match input {
                VectorInput::Text(text) => embedder.document(text),
                VectorInput::Image(image) => embedder.image(image),
            }
        };
        // A clip that fails gets an empty vector: it is never matched and
        // not tried again.
        let vector = vector
            .inspect_err(|error| tracing::warn!(%error, %id, "a clip could not be embedded"))
            .unwrap_or_default();
        let saved = app
            .state::<HistoryState>()
            .lock()
            .set_vector(*id, EMBEDDING_MODEL, &vector);
        if let Err(error) = saved {
            tracing::error!(%error, %id, "a clip's vector could not be saved");
        }
    }
    pending.len()
}

fn image_of(app: &AppHandle, id: ClipId) -> Option<Vec<u8>> {
    app.state::<HistoryState>()
        .lock()
        .image(id)
        .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be loaded"))
        .ok()
        .flatten()
}

/// The clips closest in meaning to what the user typed, best first.
///
/// # Errors
/// Fails when search by meaning is not ready or the model fails.
pub(crate) fn search_by_meaning(
    app: &AppHandle,
    query: &str,
    filter: ClipFilter,
) -> CommandResult<Vec<ClipSummary>> {
    let vector = {
        let state = app.state::<AiState>();
        let mut embedder = state.embedder();
        let embedder = embedder.as_mut().ok_or(CommandError::MeaningNotReady)?;
        embedder.query(query)?
    };
    let related = app.state::<HistoryState>().lock().similar(
        EMBEDDING_MODEL,
        &vector,
        filter,
        MEANING_LIMIT,
        RELEVANCE,
    )?;
    Ok(related.into_iter().map(|(clip, _)| clip).collect())
}
