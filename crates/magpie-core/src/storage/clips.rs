use std::str::FromStr;

use magpie_detect::{ContentType, Sensitive};
use rusqlite::types::{Type, Value};
use rusqlite::{Connection, OptionalExtension, Row, named_params, params_from_iter};

use crate::classify::ClipDraft;
use crate::clip::{ClipId, ClipKind, ClipSummary, ImageSize, SourceId, SourceSummary};
use crate::error::{Error, Result};
use crate::query::{ClipFilter, ClipQuery};
use crate::time::Timestamp;

/// Search terms shorter than this cannot use the trigram index.
const TRIGRAM_LENGTH: usize = 3;

/// Columns read into a [`ClipSummary`], in the order `summary_from_row` expects.
const SUMMARY_SELECT: &str = "
    SELECT c.id, c.kind, c.summary, c.has_formatting, c.image_width, c.image_height,
           c.file_count, c.source_id, s.name, s.identity, s.icon_png IS NOT NULL,
           c.pinned, c.created_at, c.copied_at, c.copy_count, c.size_bytes,
           c.content_type, c.sensitive
    FROM clips AS c
    LEFT JOIN sources AS s ON s.id = c.source_id";

/// The stored formats of one clip.
#[derive(Debug, Default)]
pub(crate) struct Payload {
    pub text: Option<String>,
    pub html: Option<String>,
    pub rtf: Option<Vec<u8>>,
    pub image_png: Option<Vec<u8>>,
    pub files: Vec<String>,
}

pub(crate) fn find_by_fingerprint(
    connection: &Connection,
    fingerprint: &[u8; 32],
) -> Result<Option<ClipId>> {
    Ok(connection
        .query_row(
            "SELECT id FROM clips WHERE fingerprint = :fingerprint",
            named_params! { ":fingerprint": fingerprint.as_slice() },
            |row| row.get(0),
        )
        .optional()?)
}

/// Stores a new clip with its payload and search entry.
pub(crate) fn insert(
    connection: &Connection,
    draft: &ClipDraft,
    source: Option<SourceId>,
    thumbnail: Option<&[u8]>,
    now: Timestamp,
) -> Result<ClipId> {
    let image = draft.image.as_ref();
    let id: ClipId = connection.query_row(
        "INSERT INTO clips (kind, fingerprint, summary, has_formatting, image_width,
                            image_height, file_count, size_bytes, source_id,
                            created_at, copied_at, content_type, sensitive, detected)
         VALUES (:kind, :fingerprint, :summary, :has_formatting, :image_width,
                 :image_height, :file_count, :size_bytes, :source_id, :now, :now,
                 :content_type, :sensitive, 1)
         RETURNING id",
        named_params! {
            ":kind": draft.kind,
            ":content_type": draft.content_type.map(ContentType::as_str),
            ":sensitive": draft.sensitive.map(Sensitive::as_str),
            ":fingerprint": draft.fingerprint.as_slice(),
            ":summary": draft.summary,
            ":has_formatting": has_formatting(draft),
            ":image_width": image.map(crate::capture::PngImage::width),
            ":image_height": image.map(crate::capture::PngImage::height),
            ":file_count": u32::try_from(draft.files.len()).unwrap_or(u32::MAX),
            ":size_bytes": i64::try_from(draft.size_bytes()).unwrap_or(i64::MAX),
            ":source_id": source,
            ":now": now,
        },
        |row| row.get(0),
    )?;
    connection.execute(
        "INSERT INTO clip_payloads (clip_id, text, html, rtf, image_png, thumbnail_png, files)
         VALUES (:id, :text, :html, :rtf, :image_png, :thumbnail_png, :files)",
        named_params! {
            ":id": id,
            ":text": draft.text,
            ":html": draft.html,
            ":rtf": draft.rtf,
            ":image_png": image.map(crate::capture::PngImage::bytes),
            ":thumbnail_png": thumbnail,
            ":files": serde_json::to_string(&draft.files)?,
        },
    )?;
    connection.execute(
        "INSERT INTO clip_search (rowid, content, source)
         VALUES (:id, :content, (SELECT name FROM sources WHERE id = :source_id))",
        named_params! { ":id": id, ":content": draft.search_text, ":source_id": source },
    )?;
    Ok(id)
}

/// Moves an existing clip to the top after the same content was copied again.
///
/// The fingerprint guarantees the content is the same, but the formatting
/// that came with it may differ, so HTML and RTF are replaced. A copy whose
/// source is unknown keeps the source recorded before.
pub(crate) fn refresh(
    connection: &Connection,
    id: ClipId,
    draft: &ClipDraft,
    source: Option<SourceId>,
    now: Timestamp,
) -> Result<()> {
    connection.execute(
        "UPDATE clips SET
             has_formatting = :has_formatting,
             source_id = coalesce(:source_id, source_id),
             copied_at = :now,
             copy_count = copy_count + 1
         WHERE id = :id",
        named_params! {
            ":id": id,
            ":has_formatting": has_formatting(draft),
            ":source_id": source,
            ":now": now,
        },
    )?;
    connection.execute(
        "UPDATE clip_payloads SET html = :html, rtf = :rtf WHERE clip_id = :id",
        named_params! { ":id": id, ":html": draft.html, ":rtf": draft.rtf },
    )?;
    connection.execute(
        "UPDATE clip_search
         SET source = (SELECT s.name FROM clips AS c JOIN sources AS s ON s.id = c.source_id
                       WHERE c.id = :id)
         WHERE rowid = :id",
        named_params! { ":id": id },
    )?;
    Ok(())
}

/// Moves a clip to the top because Magpie put it back on the clipboard.
pub(crate) fn mark_copied(connection: &Connection, id: ClipId, now: Timestamp) -> Result<()> {
    let changed = connection.execute(
        "UPDATE clips SET copied_at = :now, copy_count = copy_count + 1 WHERE id = :id",
        named_params! { ":id": id, ":now": now },
    )?;
    expect_one_row(changed, id)
}

pub(crate) fn set_pinned(connection: &Connection, id: ClipId, pinned: bool) -> Result<()> {
    let changed = connection.execute(
        "UPDATE clips SET pinned = :pinned WHERE id = :id",
        named_params! { ":id": id, ":pinned": pinned },
    )?;
    expect_one_row(changed, id)
}

pub(crate) fn delete(connection: &Connection, id: ClipId) -> Result<()> {
    let changed = connection.execute(
        "DELETE FROM clips WHERE id = :id",
        named_params! { ":id": id },
    )?;
    expect_one_row(changed, id)
}

/// Removes every clip that is not pinned, returning how many were removed.
pub(crate) fn delete_unpinned(connection: &Connection) -> Result<usize> {
    Ok(connection.execute("DELETE FROM clips WHERE pinned = 0", [])?)
}

/// Removes unpinned clips beyond the most recent `limit`, and those last
/// copied before `cutoff`. Pinned clips are kept and do not count.
pub(crate) fn enforce_retention(
    connection: &Connection,
    limit: u32,
    cutoff: Option<Timestamp>,
) -> Result<usize> {
    Ok(connection.execute(
        "DELETE FROM clips
         WHERE pinned = 0
           AND (copied_at < :cutoff
                OR id NOT IN (SELECT id FROM clips WHERE pinned = 0
                              ORDER BY copied_at DESC, id DESC
                              LIMIT :limit))",
        named_params! { ":limit": limit, ":cutoff": cutoff },
    )?)
}

/// Removes unpinned secrets last copied before `cutoff`.
pub(crate) fn forget_secrets(connection: &Connection, cutoff: Timestamp) -> Result<usize> {
    Ok(connection.execute(
        "DELETE FROM clips WHERE sensitive IS NOT NULL AND pinned = 0 AND copied_at < :cutoff",
        named_params! { ":cutoff": cutoff },
    )?)
}

/// Text clips recorded before detection existed, with their text.
pub(crate) fn undetected(connection: &Connection) -> Result<Vec<(ClipId, ClipKind, String)>> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.kind, p.text FROM clips AS c
         JOIN clip_payloads AS p ON p.clip_id = c.id
         WHERE c.detected = 0 AND p.text IS NOT NULL",
    )?;
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Stores what detection found for a clip, and that it was examined.
pub(crate) fn set_detection(
    connection: &Connection,
    id: ClipId,
    content_type: Option<ContentType>,
    sensitive: Option<Sensitive>,
) -> Result<()> {
    connection.execute(
        "UPDATE clips SET content_type = :content_type, sensitive = :sensitive, detected = 1
         WHERE id = :id",
        named_params! {
            ":id": id,
            ":content_type": content_type.map(ContentType::as_str),
            ":sensitive": sensitive.map(Sensitive::as_str),
        },
    )?;
    Ok(())
}

/// Marks every clip without text as examined: there is nothing to detect.
pub(crate) fn mark_textless_detected(connection: &Connection) -> Result<()> {
    connection.execute(
        "UPDATE clips SET detected = 1
         WHERE detected = 0
           AND id IN (SELECT clip_id FROM clip_payloads WHERE text IS NULL)",
        [],
    )?;
    Ok(())
}

pub(crate) fn summary(connection: &Connection, id: ClipId) -> Result<ClipSummary> {
    connection
        .query_row(
            &format!("{SUMMARY_SELECT} WHERE c.id = ?1"),
            [id],
            summary_from_row,
        )
        .optional()?
        .ok_or(Error::ClipNotFound(id))
}

/// A page of clips, most recently copied first.
///
/// Every search term must appear in the content or in the source name. Terms
/// of three characters or more use the trigram index; shorter ones fall back
/// to a scan, which ignores ASCII case but not accents.
pub(crate) fn list(connection: &Connection, query: &ClipQuery) -> Result<Vec<ClipSummary>> {
    let mut sql = format!("{SUMMARY_SELECT} WHERE 1 = 1");
    let mut parameters: Vec<Value> = Vec::new();

    push_filter(&mut sql, &mut parameters, query.filter);

    let (indexed, scanned): (Vec<&str>, Vec<&str>) = query
        .search
        .split_whitespace()
        .partition(|term| term.chars().count() >= TRIGRAM_LENGTH);
    if !indexed.is_empty() {
        sql.push_str(" AND c.id IN (SELECT rowid FROM clip_search WHERE clip_search MATCH ?)");
        parameters.push(Value::Text(match_expression(&indexed)));
    }
    for term in scanned {
        sql.push_str(
            " AND c.id IN (SELECT rowid FROM clip_search
                           WHERE content LIKE ? ESCAPE '\\' OR source LIKE ? ESCAPE '\\')",
        );
        let pattern = like_pattern(term);
        parameters.push(Value::Text(pattern.clone()));
        parameters.push(Value::Text(pattern));
    }

    sql.push_str(" ORDER BY c.copied_at DESC, c.id DESC LIMIT ? OFFSET ?");
    parameters.push(Value::Integer(query.page_size().into()));
    parameters.push(Value::Integer(query.offset.into()));

    let mut statement = connection.prepare(&sql)?;
    let clips = statement
        .query_map(params_from_iter(parameters), summary_from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(clips)
}

pub(crate) fn payload(connection: &Connection, id: ClipId) -> Result<Payload> {
    let payload = connection
        .query_row(
            "SELECT text, html, rtf, image_png, files FROM clip_payloads WHERE clip_id = :id",
            named_params! { ":id": id },
            |row| {
                Ok((
                    Payload {
                        text: row.get(0)?,
                        html: row.get(1)?,
                        rtf: row.get(2)?,
                        image_png: row.get(3)?,
                        files: Vec::new(),
                    },
                    row.get::<_, String>(4)?,
                ))
            },
        )
        .optional()?;
    let (mut payload, files) = payload.ok_or(Error::ClipNotFound(id))?;
    payload.files = serde_json::from_str(&files)?;
    Ok(payload)
}

/// The full image of an image clip.
pub(crate) fn image(connection: &Connection, id: ClipId) -> Result<Option<Vec<u8>>> {
    blob(
        connection,
        "SELECT image_png FROM clip_payloads WHERE clip_id = :id",
        id,
    )
}

/// The list-sized image of an image clip: its thumbnail, or the image itself
/// when it was small enough not to need one.
pub(crate) fn thumbnail(connection: &Connection, id: ClipId) -> Result<Option<Vec<u8>>> {
    blob(
        connection,
        "SELECT coalesce(thumbnail_png, image_png) FROM clip_payloads WHERE clip_id = :id",
        id,
    )
}

fn blob(connection: &Connection, sql: &str, id: ClipId) -> Result<Option<Vec<u8>>> {
    let value = connection
        .query_row(sql, named_params! { ":id": id }, |row| {
            row.get::<_, Option<Vec<u8>>>(0)
        })
        .optional()?;
    value.ok_or(Error::ClipNotFound(id))
}

/// Narrows a query on `clips AS c` to the clips a filter shows.
pub(crate) fn push_filter(sql: &mut String, parameters: &mut Vec<Value>, filter: ClipFilter) {
    match filter {
        ClipFilter::All => {}
        ClipFilter::Pinned => sql.push_str(" AND c.pinned = 1"),
        ClipFilter::Text => push_kind(sql, parameters, ClipKind::Text),
        ClipFilter::Links => push_kind(sql, parameters, ClipKind::Link),
        ClipFilter::Images => push_kind(sql, parameters, ClipKind::Image),
        ClipFilter::Files => push_kind(sql, parameters, ClipKind::Files),
    }
}

fn push_kind(sql: &mut String, parameters: &mut Vec<Value>, kind: ClipKind) {
    sql.push_str(" AND c.kind = ?");
    parameters.push(Value::Text(kind.as_str().to_owned()));
}

/// An FTS5 query requiring every term, each matched as a literal phrase.
fn match_expression(terms: &[&str]) -> String {
    terms
        .iter()
        .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" AND ")
}

/// A LIKE pattern matching the term anywhere, with wildcards escaped.
fn like_pattern(term: &str) -> String {
    let mut pattern = String::from("%");
    for character in term.chars() {
        if matches!(character, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

fn has_formatting(draft: &ClipDraft) -> bool {
    draft.html.is_some() || draft.rtf.is_some()
}

fn expect_one_row(changed: usize, id: ClipId) -> Result<()> {
    if changed == 0 {
        Err(Error::ClipNotFound(id))
    } else {
        Ok(())
    }
}

fn summary_from_row(row: &Row<'_>) -> rusqlite::Result<ClipSummary> {
    let image = match (row.get(4)?, row.get(5)?) {
        (Some(width), Some(height)) => Some(ImageSize { width, height }),
        _ => None,
    };
    let source = row
        .get::<_, Option<SourceId>>(7)?
        .map(|id| -> rusqlite::Result<SourceSummary> {
            Ok(SourceSummary {
                id,
                name: row.get(8)?,
                identity: row.get(9)?,
                has_icon: row.get(10)?,
            })
        })
        .transpose()?;
    Ok(ClipSummary {
        id: row.get(0)?,
        kind: row.get(1)?,
        content_type: parsed(row, 16)?,
        sensitive: parsed(row, 17)?,
        summary: row.get(2)?,
        has_formatting: row.get(3)?,
        image,
        file_count: row.get(6)?,
        source,
        pinned: row.get(11)?,
        created_at: row.get(12)?,
        copied_at: row.get(13)?,
        copy_count: row.get(14)?,
        size_bytes: unsigned(row, 15)?,
    })
}

/// Reads an optional text column that names a value, such as a content type.
fn parsed<T>(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<T>>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    row.get::<_, Option<String>>(index)?
        .map(|name| {
            name.parse().map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(index, Type::Text, Box::new(error))
            })
        })
        .transpose()
}

/// Reads a column SQLite stores as a signed integer into a `u64`.
fn unsigned(row: &Row<'_>, index: usize) -> rusqlite::Result<u64> {
    let value: i64 = row.get(index)?;
    u64::try_from(value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(index, Type::Integer, Box::new(error))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_expressions_quote_every_term() {
        assert_eq!(
            match_expression(&["say", "\"hi\""]),
            r#""say" AND """hi""""#
        );
    }

    #[test]
    fn like_patterns_escape_wildcards() {
        assert_eq!(like_pattern("5%_\\"), r"%5\%\_\\%");
    }
}
