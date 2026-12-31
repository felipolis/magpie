//! SQLite persistence: the connection, its schema and the queries on it.

pub(crate) mod clips;
pub(crate) mod encryption;
pub(crate) mod index;
pub(crate) mod settings;
pub(crate) mod sources;

use std::path::Path;
use std::time::Duration;

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, Transaction};
use rusqlite_migration::{M, Migrations};
use unicode_segmentation::UnicodeSegmentation;

use crate::error::Result;
use encryption::DatabaseKey;

/// How long a statement waits for a lock held by another connection.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Schema versions, applied in order and tracked in `PRAGMA user_version`.
fn migrations() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(include_str!("migrations/0001_initial.sql")),
        M::up(include_str!("migrations/0002_detection.sql")),
        M::up(include_str!("migrations/0003_index.sql")),
        M::up(include_str!("migrations/0004_descriptions.sql")),
        M::up(include_str!("migrations/0005_image_words.sql")),
        M::up(include_str!("migrations/0006_image_transcripts.sql")),
        M::up(include_str!("migrations/0007_reread_images.sql")),
    ])
}

/// Adds the SQL functions the queries use: `word_count(text)`, the number of
/// words in a text by Unicode's rules, which also split Chinese and Japanese
/// text, written without spaces.
fn add_functions(connection: &Connection) -> Result<()> {
    connection.create_scalar_function(
        "word_count",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        |context| {
            let words = context
                .get::<Option<String>>(0)?
                .map_or(0, |text| text.unicode_words().count());
            Ok(i64::try_from(words).unwrap_or(i64::MAX))
        },
    )?;
    Ok(())
}

/// The open database, always at the latest schema version.
#[derive(Debug)]
pub(crate) struct Database {
    connection: Connection,
}

impl Database {
    /// Opens or creates the database file, creating its folder if needed.
    /// With a key the file is encrypted, and an unencrypted one is
    /// encrypted first; without one it is plain SQLite.
    pub(crate) fn open(path: &Path, key: Option<&DatabaseKey>) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        if let Some(key) = key
            && encryption::is_plaintext(path)?
        {
            encryption::encrypt(path, key)?;
        }
        let connection = Connection::open(path)?;
        if let Some(key) = key {
            encryption::unlock(&connection, key)?;
        }
        encryption::check_readable(&connection)?;
        Self::prepare(connection)
    }

    /// A private database that disappears when dropped.
    pub(crate) fn open_in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    pub(crate) fn connection(&self) -> &Connection {
        &self.connection
    }

    pub(crate) fn transaction(&mut self) -> Result<Transaction<'_>> {
        Ok(self.connection.transaction()?)
    }

    fn prepare(mut connection: Connection) -> Result<Self> {
        connection.busy_timeout(BUSY_TIMEOUT)?;
        // Write-ahead logging keeps reads fast while the watcher writes;
        // NORMAL sync is safe with WAL and avoids an fsync per copy.
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        add_functions(&connection)?;
        migrations().to_latest(&mut connection)?;
        Ok(Self { connection })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_valid() {
        migrations().validate().expect("migrations apply cleanly");
    }

    #[test]
    fn words_are_counted_in_any_script() {
        let database = Database::open_in_memory().expect("database opens");
        let count = |text: &str| -> i64 {
            database
                .connection()
                .query_row("SELECT word_count(?1)", [text], |row| row.get(0))
                .expect("counted")
        };

        assert_eq!(count("Lunch with Ana, on Friday!"), 5);
        assert_eq!(count("Oi!"), 1);
        assert!(count("来週の東京出張") >= 3);
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let database = Database::open_in_memory().expect("database opens");
        let enabled: bool = database
            .connection()
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("pragma readable");
        assert!(enabled);
    }

    #[test]
    fn opening_a_file_creates_its_folder() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("nested").join("history.sqlite3");
        Database::open(&path, None).expect("database opens");
        assert!(path.exists());
    }
}
