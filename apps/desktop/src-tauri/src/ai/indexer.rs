//! Works through the history in the background: reads the text of images,
//! transcribes text in other scripts, describes images and makes the vectors
//! of clips, newest first, a few at a time, so new copies are indexed within
//! seconds and the old ones follow.
//!
//! Work begun before local AI was turned off, or its files deleted, is
//! dropped instead of saved: what the models found is then forgotten and
//! must stay so. An item whose model went away midway is left for later,
//! never marked as done.

use std::iter;
use std::thread;
use std::time::Duration;

use magpie_ai::EMBEDDING_MODEL;
use magpie_core::{
    ClipFilter, ClipId, ClipQuery, ClipSummary, History, PendingVector, Relevance, VectorInput,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::AiState;
use crate::error::CommandResult;
use crate::events;
use crate::state::HistoryState;

/// Clips taken from the history at a time.
const BATCH: u32 = 8;
/// Images transcribed at a time: one takes seconds per strip of lines.
const TRANSCRIPTION_BATCH: u32 = 1;
/// Images described at a time: a description takes seconds, and new copies
/// are indexed between two of them.
const DESCRIPTION_BATCH: u32 = 1;
/// How long the indexer rests when there is nothing to do.
const IDLE: Duration = Duration::from_secs(3);
const THREAD_NAME: &str = "magpie-indexer";

/// At most this many clips are found by meaning.
const MEANING_LIMIT: usize = 5;
/// At most this many clips are found by the words of a search translated.
const TRANSLATED_LIMIT: u32 = 20;
/// When a clip is related to a search. Measured on `EmbeddingGemma` 2: after
/// removing what each kind of vector shares, matches score 0.20 to 0.45
/// ("navio": a ship screenshot 0.24; "configurações": a settings screenshot,
/// by its words, 0.30; "reunião com cliente": a note in Russian 0.43), while
/// unrelated clips mostly stay at 0.16 or below, so "cachorro" or a nonsense
/// query relates nothing.
const RELEVANCE: Relevance = Relevance {
    min_similarity: 0.18,
    min_share_of_best: 0.5,
};

pub(super) fn start(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            loop {
                let read = read_images(&app);
                let transcribed = transcribe_images(&app);
                let described = describe_images(&app);
                let embedded = embed_clips(&app);
                if read + transcribed + described > 0 {
                    // Images are now found by their text and description.
                    events::history_changed(&app);
                }
                if read + transcribed + described + embedded == 0 {
                    thread::sleep(IDLE);
                }
            }
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "clips will not be indexed");
    }
}

/// How saving what a model found went.
enum Saved {
    Yes,
    Failed,
    /// Local AI was turned off, or its files deleted, since the work began.
    Stale,
}

/// Saves what a model found about a clip, unless local AI changed since the
/// work began (`generation`). The check happens under the history lock, so
/// forgetting everything after turning off cannot slip in between.
fn save(
    app: &AppHandle,
    generation: u64,
    id: ClipId,
    what: &str,
    write: impl FnOnce(&mut History) -> magpie_core::Result<()>,
) -> Saved {
    let history = app.state::<HistoryState>();
    let mut history = history.lock();
    if app.state::<AiState>().generation() != generation {
        return Saved::Stale;
    }
    match write(&mut history) {
        Ok(()) => Saved::Yes,
        Err(error) => {
            tracing::error!(%error, %id, "{what} could not be saved");
            Saved::Failed
        }
    }
}

/// Reads a batch of images, returning how many were saved.
fn read_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    let generation = state.generation();
    if state.reader().is_none() {
        return 0;
    }
    let pending = app.state::<HistoryState>().lock().unread_images(BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "images to read could not be listed");
        Vec::new()
    });
    let mut saved = 0;
    for id in pending {
        let image = image_of(app, id);
        let read = match image {
            Some(image) => {
                let mut reader = state.reader();
                // Turned off midway: the image waits for next time.
                let Some(reader) = reader.as_mut() else {
                    break;
                };
                reader
                    .read(&image)
                    .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be read"))
                    .ok()
            }
            None => None,
        };
        // An image that fails is stored as empty, so it is not tried again.
        let (text, unread_lines) = read.map_or((String::new(), 0), |read| {
            (
                read.text,
                u32::try_from(read.unread_lines).unwrap_or(u32::MAX),
            )
        });
        match save(app, generation, id, "the text of an image", |history| {
            history.set_image_text(id, &text, unread_lines)
        }) {
            Saved::Yes => saved += 1,
            Saved::Failed => {}
            Saved::Stale => break,
        }
    }
    saved
}

/// Has the assistant transcribe an image with text the reader could not
/// read, strip by strip, returning how many were saved.
fn transcribe_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    let generation = state.generation();
    let Some(assistant) = state.assistant() else {
        return 0;
    };
    let pending = app
        .state::<HistoryState>()
        .lock()
        .untranscribed_images(TRANSCRIPTION_BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "images to transcribe could not be listed");
        Vec::new()
    });
    let mut saved = 0;
    for id in pending {
        let strips = match image_of(app, id) {
            Some(image) => {
                let mut reader = state.reader();
                let Some(reader) = reader.as_mut() else {
                    break;
                };
                reader
                    .text_strips(&image)
                    .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be cut"))
                    .unwrap_or_default()
            }
            None => Vec::new(),
        };
        let mut lines = Vec::with_capacity(strips.len());
        for strip in &strips {
            match assistant.transcribe(strip) {
                Ok(text) => lines.push(text),
                Err(error) if !assistant.is_running() => {
                    state.lose_assistant(app, &assistant, &error.to_string());
                    return saved;
                }
                Err(error) => {
                    tracing::warn!(%error, %id, "an image could not be transcribed");
                    lines.clear();
                    break;
                }
            }
        }
        // An image that fails keeps what was read, and is not tried again.
        match save(
            app,
            generation,
            id,
            "the transcript of an image",
            |history| history.set_image_transcript(id, &lines.join("\n")),
        ) {
            Saved::Yes => saved += 1,
            Saved::Failed => {}
            Saved::Stale => break,
        }
    }
    saved
}

/// Describes a few images with the assistant, returning how many were saved.
fn describe_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    let generation = state.generation();
    let Some(assistant) = state.assistant() else {
        return 0;
    };
    let pending = app
        .state::<HistoryState>()
        .lock()
        .undescribed_images(DESCRIPTION_BATCH);
    let pending = pending.unwrap_or_else(|error| {
        tracing::error!(%error, "images to describe could not be listed");
        Vec::new()
    });
    let mut saved = 0;
    for id in pending {
        let description = match image_of(app, id).map(|image| assistant.describe(&image)) {
            Some(Ok(description)) => description,
            Some(Err(error)) if !assistant.is_running() => {
                state.lose_assistant(app, &assistant, &error.to_string());
                return saved;
            }
            Some(Err(error)) => {
                tracing::warn!(%error, %id, "an image could not be described");
                String::new()
            }
            None => String::new(),
        };
        // An image that fails is stored as described, so it is not tried again.
        match save(
            app,
            generation,
            id,
            "the description of an image",
            |history| history.set_image_description(id, &description),
        ) {
            Saved::Yes => saved += 1,
            Saved::Failed => {}
            Saved::Stale => break,
        }
    }
    saved
}

/// Makes the vectors of a batch of clips, returning how many were saved.
fn embed_clips(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
    let generation = state.generation();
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
    let mut saved = 0;
    for PendingVector { id, source, input } in pending {
        let vector = {
            let mut embedder = state.embedder();
            let Some(embedder) = embedder.as_mut() else {
                break;
            };
            match &input {
                VectorInput::Text(text) => embedder.document(text),
                VectorInput::Image(image) => embedder.image(image),
            }
        };
        // A clip that fails gets an empty vector: it is never matched and
        // not tried again.
        let vector = vector
            .inspect_err(|error| tracing::warn!(%error, %id, "a clip could not be embedded"))
            .unwrap_or_default();
        match save(app, generation, id, "a clip's vector", |history| {
            history.set_vector(id, source, EMBEDDING_MODEL, &vector)
        }) {
            Saved::Yes => saved += 1,
            Saved::Failed => {}
            Saved::Stale => break,
        }
    }
    saved
}

fn image_of(app: &AppHandle, id: ClipId) -> Option<Vec<u8>> {
    app.state::<HistoryState>()
        .lock()
        .image(id)
        .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be loaded"))
        .ok()
        .flatten()
}

/// What a search finds beyond its own words.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeaningMatches {
    /// Clips with every word of the search translated to English (image
    /// descriptions are in English), most recent first; empty when the
    /// search is English already.
    translated: Vec<ClipSummary>,
    /// Clips related by meaning to the search or to its translation,
    /// closest first; empty while search by meaning is not open.
    related: Vec<ClipSummary>,
}

/// The clips a search finds through its English translation and by
/// meaning.
///
/// # Errors
/// Fails when a model or the history fails.
pub(crate) fn search_by_meaning(
    app: &AppHandle,
    search: &str,
    filter: ClipFilter,
) -> CommandResult<MeaningMatches> {
    let state = app.state::<AiState>();
    let english = state.english_search(search);
    let vectors = match state.embedder().as_mut() {
        Some(embedder) => iter::once(search)
            .chain(english.as_deref())
            .map(|query| embedder.query(query))
            .collect::<Result<Vec<_>, _>>()?,
        None => Vec::new(),
    };
    let history = app.state::<HistoryState>();
    let history = history.lock();
    // A clip related to both the search and its translation counts by the
    // closer of the two.
    let mut related: Vec<(ClipSummary, f32)> = Vec::new();
    for vector in &vectors {
        for (clip, similarity) in
            history.similar(EMBEDDING_MODEL, vector, filter, MEANING_LIMIT, RELEVANCE)?
        {
            match related.iter_mut().find(|(listed, _)| listed.id == clip.id) {
                Some((_, best)) => *best = best.max(similarity),
                None => related.push((clip, similarity)),
            }
        }
    }
    related.sort_by(|first, second| second.1.total_cmp(&first.1));
    related.truncate(MEANING_LIMIT);
    let translated = match english {
        Some(english) => history.list(&ClipQuery {
            search: english,
            filter,
            ..ClipQuery::first_page(TRANSLATED_LIMIT)
        })?,
        None => Vec::new(),
    };
    Ok(MeaningMatches {
        translated,
        related: related.into_iter().map(|(clip, _)| clip).collect(),
    })
}
