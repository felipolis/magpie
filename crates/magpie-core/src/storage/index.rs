//! What local models found in clips: text read from images and vectors for
//! search by meaning.

use std::collections::HashMap;

use rusqlite::types::Value;
use rusqlite::{Connection, named_params, params_from_iter};

use magpie_detect::ContentType;

use crate::clip::{ClipId, ClipKind};
use crate::error::Result;
use crate::query::ClipFilter;
use crate::storage::clips::push_filter;

/// Bytes in one stored vector component.
const F32_BYTES: usize = size_of::<f32>();
/// Vectors shorter than this are taken as having no direction at all.
const MIN_LENGTH: f32 = 1e-6;
/// The fewest words a text needs to get a vector.
const MIN_WORDS: u32 = 3;
/// Fewer vectors than this say too little about what clips share to tell a
/// related one from the rest (the mean of one vector is that vector), so
/// search by meaning waits for a few more clips.
const MIN_VECTORS: usize = 8;

/// The clips whose meaning a vector captures, as a condition on `clips AS c`
/// joined with `clip_search AS s`: images, and texts of three words or more
/// that say something. A greeting, a bare link or a single value (a phone
/// number, a calculation) carries too little meaning, and its vector comes
/// out close to any query; searching finds those by their words instead.
/// Words are counted by Unicode's rules, so a sentence in Chinese or
/// Japanese, written without spaces, counts too.
fn meaningful() -> String {
    let saying: Vec<String> = ContentType::ALL
        .into_iter()
        .filter(|content_type| content_type.says_something())
        .map(|content_type| format!("'{}'", content_type.as_str()))
        .collect();
    format!(
        "(c.kind = 'image' OR (c.kind = 'text'
            AND (c.content_type IS NULL OR c.content_type IN ({}))
            AND word_count(s.content) >= {MIN_WORDS}))",
        saying.join(", ")
    )
}

/// What makes a clip related to a query.
///
/// Embedding models put every vector near a shared direction, so raw
/// similarities all look alike and a few generic clips seem close to any
/// query. Similarities are therefore taken after removing what the vectors
/// searched have in common (their mean), which leaves what sets each one
/// apart. Vectors made from images and from text sit in different regions,
/// so each kind is measured against its own mean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relevance {
    /// The least similarity, after that correction, a related clip has.
    pub min_similarity: f32,
    /// The least part of the best match's similarity a related clip has.
    pub min_share_of_best: f32,
}

/// What a model is given to make a clip's vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VectorInput {
    Text(String),
    Image(Vec<u8>),
}

/// What a vector is made from. A clip has at most one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorSource {
    /// The clip itself: its text, or its image.
    Content,
    /// The words found in an image: the text read from it and its
    /// description. Through them, a search in any language finds what an
    /// image says better than through the image alone.
    ImageWords,
}

impl VectorSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::Content => "content",
            Self::ImageWords => "image_words",
        }
    }
}

/// A vector a clip is missing, and what to give the model to make it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingVector {
    pub id: ClipId,
    pub source: VectorSource,
    pub input: VectorInput,
}

/// Image clips not read yet, most recent first.
pub(crate) fn unread_images(connection: &Connection, limit: u32) -> Result<Vec<ClipId>> {
    let mut statement = connection.prepare(
        "SELECT id FROM clips WHERE kind = 'image' AND image_read = 0
         ORDER BY copied_at DESC LIMIT ?1",
    )?;
    let ids = statement
        .query_map([limit], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Stores the text read from an image, and how many lines of words in it
/// could not be read, and makes the text searchable.
pub(crate) fn set_image_text(
    connection: &Connection,
    id: ClipId,
    text: &str,
    unread_lines: u32,
) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_text = NULLIF(:text, ''), image_read = 1,
                          image_unread_lines = :unread
         WHERE id = :id",
        named_params! { ":id": id, ":text": text, ":unread": unread_lines },
    )?;
    refresh_image_search(connection, "c.id = :id", named_params! { ":id": id })
}

/// Image clips with lines of words that could not be read, most recent
/// first.
pub(crate) fn untranscribed_images(connection: &Connection, limit: u32) -> Result<Vec<ClipId>> {
    let mut statement = connection.prepare(
        "SELECT id FROM clips WHERE kind = 'image' AND image_unread_lines > 0
         ORDER BY copied_at DESC LIMIT ?1",
    )?;
    let ids = statement
        .query_map([limit], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Stores the whole text of an image as the assistant transcribed it, in
/// place of what was read; an empty transcript keeps what was read. Either
/// way, the image is not transcribed again.
pub(crate) fn set_image_transcript(connection: &Connection, id: ClipId, text: &str) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_text = coalesce(NULLIF(:text, ''), image_text),
                          image_unread_lines = 0
         WHERE id = :id",
        named_params! { ":id": id, ":text": text },
    )?;
    refresh_image_search(connection, "c.id = :id", named_params! { ":id": id })
}

/// Image clips not described yet, most recent first.
pub(crate) fn undescribed_images(connection: &Connection, limit: u32) -> Result<Vec<ClipId>> {
    let mut statement = connection.prepare(
        "SELECT id FROM clips WHERE kind = 'image' AND image_described = 0
         ORDER BY copied_at DESC LIMIT ?1",
    )?;
    let ids = statement
        .query_map([limit], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Stores what an image shows and makes it searchable.
pub(crate) fn set_image_description(
    connection: &Connection,
    id: ClipId,
    description: &str,
) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_description = NULLIF(:description, ''), image_described = 1
         WHERE id = :id",
        named_params! { ":id": id, ":description": description },
    )?;
    refresh_image_search(connection, "c.id = :id", named_params! { ":id": id })
}

/// Forgets every image description, once the assistant is turned off.
pub(crate) fn forget_image_descriptions(connection: &Connection) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_description = NULL, image_described = 0 WHERE kind = 'image'",
        [],
    )?;
    refresh_image_search(connection, "c.kind = 'image'", &[])
}

/// Rebuilds the search entry of images from what is known of them: the text
/// read from them and their description. The vector of their words no
/// longer matches, so it is made again.
fn refresh_image_search(
    connection: &Connection,
    condition: &str,
    parameters: &[(&str, &dyn rusqlite::ToSql)],
) -> Result<()> {
    let images = format!("SELECT c.id FROM clips AS c WHERE c.kind = 'image' AND {condition}");
    connection.execute(
        &format!(
            "UPDATE clip_search SET content = (
                 SELECT trim(
                     coalesce(c.image_text, '') || char(10) || coalesce(c.image_description, ''),
                     ' ' || char(10)
                 )
                 FROM clips AS c WHERE c.id = clip_search.rowid
             )
             WHERE rowid IN ({images})"
        ),
        parameters,
    )?;
    connection.execute(
        &format!("DELETE FROM clip_vectors WHERE source = 'image_words' AND clip_id IN ({images})"),
        parameters,
    )?;
    Ok(())
}

/// Forgets every text read from images, once reading them is turned off.
pub(crate) fn forget_image_text(connection: &Connection) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_text = NULL, image_read = 0, image_unread_lines = 0
         WHERE kind = 'image'",
        [],
    )?;
    refresh_image_search(connection, "c.kind = 'image'", &[])
}

/// The text read from an image and its description, when known.
pub(crate) fn image_insight(
    connection: &Connection,
    id: ClipId,
) -> Result<(Option<String>, Option<String>)> {
    Ok(connection.query_row(
        "SELECT image_text, image_description FROM clips WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

/// The vectors clips are missing from this model, most recent clip first,
/// with what the model is given for each: a clip's searchable text or its
/// image, and the words found in an image. Secrets are left out.
pub(crate) fn without_vector(
    connection: &Connection,
    model: &str,
    limit: u32,
) -> Result<Vec<PendingVector>> {
    // Clips that cannot get a vector are left out here, not after the
    // limit: otherwise they would fill every batch and stall the rest.
    let mut statement = connection.prepare(&format!(
        "SELECT c.id, 'content' AS source, c.kind, s.content, p.image_png,
                c.copied_at AS copied_at
         FROM clips AS c
         JOIN clip_payloads AS p ON p.clip_id = c.id
         JOIN clip_search AS s ON s.rowid = c.id
         LEFT JOIN clip_vectors AS v
             ON v.clip_id = c.id AND v.source = 'content' AND v.model = :model
         WHERE v.clip_id IS NULL AND c.sensitive IS NULL AND {meaningful}
           AND (c.kind <> 'image' OR p.image_png IS NOT NULL)
         UNION ALL
         SELECT c.id, 'image_words', c.kind, s.content, NULL, c.copied_at
         FROM clips AS c
         JOIN clip_search AS s ON s.rowid = c.id
         LEFT JOIN clip_vectors AS v
             ON v.clip_id = c.id AND v.source = 'image_words' AND v.model = :model
         WHERE v.clip_id IS NULL AND c.sensitive IS NULL AND c.kind = 'image'
           AND word_count(s.content) >= {MIN_WORDS}
         ORDER BY copied_at DESC, source LIMIT :limit",
        meaningful = meaningful()
    ))?;
    let rows = statement
        .query_map(named_params! { ":model": model, ":limit": limit }, |row| {
            let id: ClipId = row.get(0)?;
            let image = row.get::<_, ClipKind>(2)? == ClipKind::Image;
            let pending = if row.get::<_, String>(1)? == VectorSource::ImageWords.as_str() {
                PendingVector {
                    id,
                    source: VectorSource::ImageWords,
                    input: VectorInput::Text(row.get(3)?),
                }
            } else {
                PendingVector {
                    id,
                    source: VectorSource::Content,
                    input: if image {
                        VectorInput::Image(row.get(4)?)
                    } else {
                        VectorInput::Text(row.get(3)?)
                    },
                }
            };
            Ok(pending)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub(crate) fn set_vector(
    connection: &Connection,
    id: ClipId,
    source: VectorSource,
    model: &str,
    vector: &[f32],
) -> Result<()> {
    let bytes: Vec<u8> = vector
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    connection.execute(
        "INSERT INTO clip_vectors (clip_id, source, model, vector)
         VALUES (:id, :source, :model, :vector)
         ON CONFLICT (clip_id, source) DO UPDATE
         SET model = excluded.model, vector = excluded.vector",
        named_params! {
            ":id": id,
            ":source": source.as_str(),
            ":model": model,
            ":vector": bytes,
        },
    )?;
    Ok(())
}

/// Forgets every vector, once search by meaning is turned off.
pub(crate) fn forget_vectors(connection: &Connection) -> Result<()> {
    connection.execute("DELETE FROM clip_vectors", [])?;
    Ok(())
}

/// A vector to compare, with what it was made from.
struct Stored {
    id: ClipId,
    /// Made from an image's pixels, rather than from text.
    picture: bool,
    vector: Vec<f32>,
}

/// The clips related in meaning to a query vector, closest first, with
/// their similarity as [`Relevance`] measures it. A clip with two vectors
/// (an image and its words) counts by the closer one.
///
/// What vectors share is measured over the whole history, whatever the
/// filter, so a clip scores the same under every filter. Image and text
/// vectors are each measured against their own mean, or against the mean
/// of all when one kind has too few vectors for a mean of its own.
pub(crate) fn similar(
    connection: &Connection,
    model: &str,
    query: &[f32],
    filter: ClipFilter,
    limit: usize,
    relevance: Relevance,
) -> Result<Vec<(ClipId, f32)>> {
    let dimensions = query.len();
    let everything = stored_vectors(connection, model, dimensions, None)?;
    if everything.len() < MIN_VECTORS {
        return Ok(Vec::new());
    }
    let overall = mean(
        everything.iter().map(|stored| stored.vector.as_slice()),
        dimensions,
    );
    let mean_of = |picture: bool| {
        let group: Vec<&[f32]> = everything
            .iter()
            .filter(|stored| stored.picture == picture)
            .map(|stored| stored.vector.as_slice())
            .collect();
        if group.len() < MIN_VECTORS {
            overall.clone()
        } else {
            mean(group.into_iter(), dimensions)
        }
    };
    let text_mean = mean_of(false);
    let picture_mean = mean_of(true);
    let text_query = apart(query, &text_mean);
    let picture_query = apart(query, &picture_mean);
    let candidates = match filter {
        ClipFilter::All => everything,
        filter => stored_vectors(connection, model, dimensions, Some(filter))?,
    };
    let mut closest: HashMap<ClipId, f32> = HashMap::new();
    for stored in &candidates {
        let (query, common) = if stored.picture {
            (&picture_query, &picture_mean)
        } else {
            (&text_query, &text_mean)
        };
        let similarity = dot(query, &apart(&stored.vector, common));
        closest
            .entry(stored.id)
            .and_modify(|best| *best = best.max(similarity))
            .or_insert(similarity);
    }
    let mut scored: Vec<(ClipId, f32)> = closest.into_iter().collect();
    let best = scored
        .iter()
        .map(|&(_, similarity)| similarity)
        .fold(f32::MIN, f32::max);
    scored.retain(|&(_, similarity)| {
        similarity >= relevance.min_similarity && similarity >= best * relevance.min_share_of_best
    });
    // Ties go to the newer clip, so the order never depends on the map's.
    scored.sort_by(|first, second| {
        second
            .1
            .total_cmp(&first.1)
            .then(second.0.get().cmp(&first.0.get()))
    });
    scored.truncate(limit);
    Ok(scored)
}

/// The vectors of this model that search by meaning compares, of clips the
/// filter keeps (all when there is none). Secrets are left out.
fn stored_vectors(
    connection: &Connection,
    model: &str,
    dimensions: usize,
    filter: Option<ClipFilter>,
) -> Result<Vec<Stored>> {
    let mut sql = format!(
        "SELECT v.clip_id, c.kind = 'image' AND v.source = 'content', v.vector
         FROM clip_vectors AS v
         JOIN clips AS c ON c.id = v.clip_id
         JOIN clip_search AS s ON s.rowid = c.id
         WHERE v.model = ? AND c.sensitive IS NULL AND {}",
        meaningful()
    );
    let mut parameters = vec![Value::Text(model.to_owned())];
    if let Some(filter) = filter {
        push_filter(&mut sql, &mut parameters, filter);
    }
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(parameters), |row| {
        Ok((
            row.get::<_, ClipId>(0)?,
            row.get::<_, bool>(1)?,
            row.get::<_, Vec<u8>>(2)?,
        ))
    })?;
    let mut stored = Vec::new();
    for row in rows {
        let (id, picture, bytes) = row?;
        if let Some(vector) = decode(&bytes, dimensions) {
            stored.push(Stored {
                id,
                picture,
                vector,
            });
        }
    }
    Ok(stored)
}

/// A stored vector of the query's size; others (such as the empty one of a
/// clip that could not be embedded) are not compared.
fn decode(stored: &[u8], dimensions: usize) -> Option<Vec<f32>> {
    if stored.len() != dimensions * F32_BYTES {
        return None;
    }
    let (chunks, _) = stored.as_chunks::<F32_BYTES>();
    Some(
        chunks
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes))
            .collect(),
    )
}

/// The mean of the vectors: the direction they share.
#[expect(
    clippy::cast_precision_loss,
    reason = "a history holds at most a few thousand clips, far below 2^23"
)]
fn mean<'a>(vectors: impl Iterator<Item = &'a [f32]>, dimensions: usize) -> Vec<f32> {
    let mut sum = vec![0.0; dimensions];
    let mut count = 0_usize;
    for vector in vectors {
        for (total, value) in sum.iter_mut().zip(vector) {
            *total += value;
        }
        count += 1;
    }
    let count = count.max(1) as f32;
    sum.into_iter().map(|total| total / count).collect()
}

/// What sets a vector apart from the shared direction, at unit length.
fn apart(vector: &[f32], common: &[f32]) -> Vec<f32> {
    let difference: Vec<f32> = vector.iter().zip(common).map(|(v, c)| v - c).collect();
    let length = dot(&difference, &difference).sqrt();
    if length < MIN_LENGTH {
        return vec![0.0; difference.len()];
    }
    difference.into_iter().map(|value| value / length).collect()
}

fn dot(first: &[f32], second: &[f32]) -> f32 {
    first.iter().zip(second).map(|(a, b)| a * b).sum()
}
