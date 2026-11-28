use rusqlite::{Connection, OptionalExtension, named_params};

use crate::capture::SourceApp;
use crate::clip::{SourceId, SourceSummary};
use crate::error::Result;

/// Records the application, updating its name and icon, and returns its id.
pub(crate) fn upsert(connection: &Connection, app: &SourceApp) -> Result<SourceId> {
    let icon = app.icon.as_ref().map(crate::capture::PngImage::bytes);
    let id = connection.query_row(
        "INSERT INTO sources (identity, name, icon_png)
         VALUES (:identity, :name, :icon)
         ON CONFLICT (identity) DO UPDATE SET
             name = excluded.name,
             icon_png = coalesce(excluded.icon_png, sources.icon_png)
         RETURNING id",
        named_params! { ":identity": app.identity, ":name": app.name, ":icon": icon },
        |row| row.get(0),
    )?;
    Ok(id)
}

/// The icon of an application, if one was captured.
pub(crate) fn icon(connection: &Connection, id: SourceId) -> Result<Option<Vec<u8>>> {
    let icon = connection
        .query_row(
            "SELECT icon_png FROM sources WHERE id = :id",
            named_params! { ":id": id },
            |row| row.get::<_, Option<Vec<u8>>>(0),
        )
        .optional()?;
    Ok(icon.flatten())
}

/// Every application that has clips in the history, by name.
pub(crate) fn list(connection: &Connection) -> Result<Vec<SourceSummary>> {
    let mut statement = connection.prepare(
        "SELECT id, name, identity, icon_png IS NOT NULL
         FROM sources
         ORDER BY name COLLATE NOCASE",
    )?;
    let sources = statement
        .query_map([], |row| {
            Ok(SourceSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                identity: row.get(2)?,
                has_icon: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(sources)
}

/// Removes applications no clip refers to anymore.
pub(crate) fn remove_unused(connection: &Connection) -> Result<()> {
    connection.execute(
        "DELETE FROM sources
         WHERE id NOT IN (SELECT source_id FROM clips WHERE source_id IS NOT NULL)",
        [],
    )?;
    Ok(())
}
