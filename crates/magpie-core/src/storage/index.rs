//! What local models found in clips: text read from images and vectors for
//! search by meaning.

use rusqlite::types::Value;
use rusqlite::{Connection, named_params, params_from_iter};

use crate::clip::{ClipId, ClipKind};
use crate::error::Result;
use crate::query::ClipFilter;
use crate::storage::clips::push_filter;

/// Bytes in one stored vector component.
const F32_BYTES: usize = size_of::<f32>();
/// The spread of similarities is never taken as smaller than this, so a
/// history of near-identical clips does not make every one stand out.
const MIN_SPREAD: f32 = 0.01;

/// What makes a clip related to a query. Embedding models give even
/// unrelated texts a fair similarity, so a match must also stand out from
/// how alike the query is to the history as a whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relevance {
    /// The least similarity a related clip has.
    pub min_similarity: f32,
    /// How many standard deviations above the mean similarity, across the
    /// clips searched, a related clip must be.
    pub min_standout: f32,
    /// Added to the similarity of images: a written query is always a bit
    /// less like an image than like a text, which would otherwise keep
    /// matching images from standing out among texts.
    pub image_offset: f32,
}

/// What a model is given to make a clip's vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VectorInput {
    Text(String),
    Image(Vec<u8>),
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

/// Stores the text read from an image and makes it searchable.
pub(crate) fn set_image_text(connection: &Connection, id: ClipId, text: &str) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_text = NULLIF(:text, ''), image_read = 1 WHERE id = :id",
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
/// read from them and their description.
fn refresh_image_search(
    connection: &Connection,
    condition: &str,
    parameters: &[(&str, &dyn rusqlite::ToSql)],
) -> Result<()> {
    connection.execute(
        &format!(
            "UPDATE clip_search SET content = (
                 SELECT trim(coalesce(c.image_text, '') || char(10) || coalesce(c.image_description, ''))
                 FROM clips AS c WHERE c.id = clip_search.rowid
             )
             WHERE rowid IN (SELECT c.id FROM clips AS c WHERE c.kind = 'image' AND {condition})"
        ),
        parameters,
    )?;
    Ok(())
}

/// Forgets every text read from images, once reading them is turned off.
pub(crate) fn forget_image_text(connection: &Connection) -> Result<()> {
    connection.execute(
        "UPDATE clips SET image_text = NULL, image_read = 0 WHERE kind = 'image'",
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

/// Clips without a vector from this model, most recent first, with what the
/// model is given for each: the searchable text, or the image itself.
/// Secrets are left out.
pub(crate) fn without_vector(
    connection: &Connection,
    model: &str,
    limit: u32,
) -> Result<Vec<(ClipId, VectorInput)>> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.kind, s.content, p.image_png FROM clips AS c
         JOIN clip_payloads AS p ON p.clip_id = c.id
         LEFT JOIN clip_search AS s ON s.rowid = c.id
         LEFT JOIN clip_vectors AS v ON v.clip_id = c.id AND v.model = :model
         WHERE v.clip_id IS NULL AND c.sensitive IS NULL
         ORDER BY c.copied_at DESC LIMIT :limit",
    )?;
    let rows = statement
        .query_map(named_params! { ":model": model, ":limit": limit }, |row| {
            let id: ClipId = row.get(0)?;
            let kind: ClipKind = row.get(1)?;
            let input = match kind {
                ClipKind::Image => row.get::<_, Option<Vec<u8>>>(3)?.map(VectorInput::Image),
                _ => row
                    .get::<_, Option<String>>(2)?
                    .filter(|text| !text.trim().is_empty())
                    .map(VectorInput::Text),
            };
            Ok((id, input))
        })?
        .filter_map(|row| match row {
            Ok((id, Some(input))) => Some(Ok((id, input))),
            Ok((_, None)) => None,
            Err(error) => Some(Err(error)),
        })
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub(crate) fn set_vector(
    connection: &Connection,
    id: ClipId,
    model: &str,
    vector: &[f32],
) -> Result<()> {
    let bytes: Vec<u8> = vector
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    connection.execute(
        "INSERT INTO clip_vectors (clip_id, model, vector) VALUES (:id, :model, :vector)
         ON CONFLICT (clip_id) DO UPDATE SET model = excluded.model, vector = excluded.vector",
        named_params! { ":id": id, ":model": model, ":vector": bytes },
    )?;
    Ok(())
}

/// Forgets every vector, once search by meaning is turned off.
pub(crate) fn forget_vectors(connection: &Connection) -> Result<()> {
    connection.execute("DELETE FROM clip_vectors", [])?;
    Ok(())
}

/// The clips related in meaning to a query vector, closest first, with
/// their similarity.
pub(crate) fn similar(
    connection: &Connection,
    model: &str,
    query: &[f32],
    filter: ClipFilter,
    limit: usize,
    relevance: Relevance,
) -> Result<Vec<(ClipId, f32)>> {
    let mut sql = String::from(
        "SELECT v.clip_id, v.vector, c.kind = 'image' FROM clip_vectors AS v
         JOIN clips AS c ON c.id = v.clip_id
         WHERE v.model = ? AND c.sensitive IS NULL",
    );
    let mut parameters = vec![Value::Text(model.to_owned())];
    push_filter(&mut sql, &mut parameters, filter);
    let mut statement = connection.prepare(&sql)?;
    let mut scored = statement
        .query_map(params_from_iter(parameters), |row| {
            Ok((
                row.get::<_, ClipId>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, bool>(2)?,
            ))
        })?
        .filter_map(|row| match row {
            Ok((id, bytes, image)) => dot(query, &bytes).map(|similarity| {
                let offset = if image { relevance.image_offset } else { 0.0 };
                Ok((id, similarity + offset))
            }),
            Err(error) => Some(Err(error)),
        })
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let (mean, spread) = mean_and_spread(&scored);
    scored.retain(|&(_, similarity)| {
        similarity >= relevance.min_similarity
            && (similarity - mean) / spread >= relevance.min_standout
    });
    scored.sort_by(|first, second| second.1.total_cmp(&first.1));
    scored.truncate(limit);
    Ok(scored)
}

/// The mean similarity and its standard deviation, floored at [`MIN_SPREAD`].
#[expect(
    clippy::cast_precision_loss,
    reason = "a history holds at most a few thousand clips, far below 2^23"
)]
fn mean_and_spread(scored: &[(ClipId, f32)]) -> (f32, f32) {
    if scored.is_empty() {
        return (0.0, MIN_SPREAD);
    }
    let count = scored.len() as f32;
    let mean = scored.iter().map(|(_, similarity)| similarity).sum::<f32>() / count;
    let variance = scored
        .iter()
        .map(|(_, similarity)| (similarity - mean).powi(2))
        .sum::<f32>()
        / count;
    (mean, variance.sqrt().max(MIN_SPREAD))
}

/// The dot product of a vector and a stored one: their cosine similarity,
/// both being of unit length. A stored vector of another size (such as the
/// empty one of a clip that could not be embedded) is not compared.
fn dot(query: &[f32], stored: &[u8]) -> Option<f32> {
    if stored.len() != query.len() * F32_BYTES {
        return None;
    }
    let (chunks, _) = stored.as_chunks::<F32_BYTES>();
    Some(
        chunks
            .iter()
            .zip(query)
            .map(|(bytes, value)| f32::from_le_bytes(*bytes) * value)
            .sum(),
    )
}
