//! Works through the history in the background: reads the text of images,
//! describes them and makes the vectors of clips, newest first, a few at a
//! time, so new copies are indexed within seconds and the old ones follow.

use std::iter;
use std::thread;
use std::time::Duration;

use magpie_ai::EMBEDDING_MODEL;
use magpie_core::{
    ClipFilter, ClipId, ClipQuery, ClipSummary, PendingVector, Relevance, VectorInput,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::AiState;
use crate::error::{CommandError, CommandResult};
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
        let read = image_of(app, id).and_then(|image| {
            let mut reader = state.reader();
            let reader = reader.as_mut()?;
            reader
                .read(&image)
                .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be read"))
                .ok()
        });
        // An image that fails is stored as empty, so it is not tried again.
        let (text, unread_lines) = read.map_or((String::new(), 0), |read| {
            (
                read.text,
                u32::try_from(read.unread_lines).unwrap_or(u32::MAX),
            )
        });
        let saved = app
            .state::<HistoryState>()
            .lock()
            .set_image_text(id, &text, unread_lines);
        if let Err(error) = saved {
            tracing::error!(%error, %id, "the text of an image could not be saved");
        }
    }
    pending.len()
}

/// Has the assistant transcribe an image with text the reader could not
/// read, strip by strip, returning how many were transcribed.
fn transcribe_images(app: &AppHandle) -> usize {
    let state = app.state::<AiState>();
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
    for &id in &pending {
        let strips = image_of(app, id).and_then(|image| {
            let mut reader = state.reader();
            reader
                .as_mut()?
                .text_strips(&image)
                .inspect_err(|error| tracing::warn!(%error, %id, "an image could not be cut"))
                .ok()
        });
        let transcript: Option<Vec<String>> = strips.and_then(|strips| {
            strips
                .iter()
                .map(|strip| assistant.transcribe(strip))
                .collect::<Result<_, _>>()
                .inspect_err(|error| {
                    tracing::warn!(%error, %id, "an image could not be transcribed");
                })
                .ok()
        });
        // An image that fails keeps what was read, and is not tried again.
        let saved = app
            .state::<HistoryState>()
            .lock()
            .set_image_transcript(id, &transcript.unwrap_or_default().join("\n"));
        if let Err(error) = saved {
            tracing::error!(%error, %id, "the transcript of an image could not be saved");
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
    for PendingVector { id, source, input } in &pending {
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
        let saved =
            app.state::<HistoryState>()
                .lock()
                .set_vector(*id, *source, EMBEDDING_MODEL, &vector);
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

/// What a search finds beyond its own words.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeaningMatches {
    /// Clips with every word of the search translated to English (image
    /// descriptions are in English), most recent first; empty when the
    /// search is English already.
    translated: Vec<ClipSummary>,
    /// Clips related by meaning to the search or to its translation,
    /// closest first.
    related: Vec<ClipSummary>,
}

/// The clips a search finds through its English translation and by
/// meaning.
///
/// # Errors
/// Fails when search by meaning is not ready or the model fails.
pub(crate) fn search_by_meaning(
    app: &AppHandle,
    search: &str,
    filter: ClipFilter,
) -> CommandResult<MeaningMatches> {
    let state = app.state::<AiState>();
    let english = state.english_search(search);
    let vectors = {
        let mut embedder = state.embedder();
        let embedder = embedder.as_mut().ok_or(CommandError::MeaningNotReady)?;
        iter::once(search)
            .chain(english.as_deref())
            .map(|query| embedder.query(query))
            .collect::<Result<Vec<_>, _>>()?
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
