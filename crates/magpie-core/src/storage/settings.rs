use rusqlite::{Connection, OptionalExtension, named_params};

use crate::error::Result;
use crate::settings::Settings;

/// The saved settings, or `None` before the user changed anything.
pub(crate) fn load(connection: &Connection) -> Result<Option<Settings>> {
    let document: Option<String> = connection
        .query_row("SELECT document FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    document
        .map(|document| serde_json::from_str(&document).map_err(Into::into))
        .transpose()
}

pub(crate) fn save(connection: &Connection, settings: &Settings) -> Result<()> {
    connection.execute(
        "INSERT INTO settings (id, document) VALUES (1, :document)
         ON CONFLICT (id) DO UPDATE SET document = excluded.document",
        named_params! { ":document": serde_json::to_string(settings)? },
    )?;
    Ok(())
}
