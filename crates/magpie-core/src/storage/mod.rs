//! SQLite persistence: the connection, its schema and the queries on it.

pub(crate) mod clips;
pub(crate) mod index;
pub(crate) mod settings;
pub(crate) mod sources;

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, Transaction};
use rusqlite_migration::{M, Migrations};

use crate::error::Result;

/// How long a statement waits for a lock held by another connection.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Schema versions, applied in order and tracked in `PRAGMA user_version`.
fn migrations() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(include_str!("migrations/0001_initial.sql")),
        M::up(include_str!("migrations/0002_detection.sql")),
        M::up(include_str!("migrations/0003_index.sql")),
        M::up(include_str!("migrations/0004_descriptions.sql")),
    ])
}

/// The open database, always at the latest schema version.
#[derive(Debug)]
pub(crate) struct Database {
    connection: Connection,
}

impl Database {
    /// Opens or creates the database file, creating its folder if needed.
    pub(crate) fn open(path: &Path) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        Self::prepare(Connection::open(path)?)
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
        Database::open(&path).expect("database opens");
        assert!(path.exists());
    }
}
