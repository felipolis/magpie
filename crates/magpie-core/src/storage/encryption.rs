//! The history file is SQLCipher: AES-256, with a random key the platform
//! keeps in its credential store. Histories saved before encryption are
//! encrypted in place the first time they are opened with a key.

use std::fmt::{self, Write as _};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode, params};

use crate::error::{Error, Result};

/// The first bytes of every unencrypted SQLite file. An encrypted file
/// starts with random salt instead.
const PLAINTEXT_HEADER: &[u8; 16] = b"SQLite format 3\0";
/// The name the encrypted copy is attached under while it is written.
const COPY_SCHEMA: &str = "encrypted";

/// The 256-bit key the history file is encrypted with.
#[derive(Clone, PartialEq, Eq)]
pub struct DatabaseKey([u8; DatabaseKey::BYTES]);

impl DatabaseKey {
    /// Length of a key, in bytes.
    pub const BYTES: usize = 32;

    /// A new key from the operating system's secure random source.
    ///
    /// # Errors
    /// Fails only when the operating system has no random source.
    pub fn generate() -> Result<Self> {
        let mut bytes = [0; Self::BYTES];
        getrandom::fill(&mut bytes).map_err(Error::Random)?;
        Ok(Self(bytes))
    }

    /// A key saved earlier with [`DatabaseKey::as_bytes`], or `None` when
    /// `bytes` is not one.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// SQLCipher's raw key form, `x'<64 hex digits>'`, which skips the
    /// passphrase derivation a random key does not need.
    fn raw(&self) -> String {
        let mut raw = String::with_capacity(3 + 2 * Self::BYTES);
        raw.push_str("x'");
        for byte in self.0 {
            let _ = write!(raw, "{byte:02x}");
        }
        raw.push('\'');
        raw
    }
}

impl fmt::Debug for DatabaseKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DatabaseKey(..)")
    }
}

/// Unlocks a freshly opened connection. Must come before anything else
/// reads the file.
pub(super) fn unlock(connection: &Connection, key: &DatabaseKey) -> Result<()> {
    connection.pragma_update(None, "key", key.raw())?;
    Ok(())
}

/// Reads the schema, the first read that needs the right key. A file
/// encrypted with another key, or opened without one, is
/// [`Error::Unreadable`].
pub(super) fn check_readable(connection: &Connection) -> Result<()> {
    connection
        .query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))
        .map_err(|error| match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase) => Error::Unreadable,
            _ => Error::Database(error),
        })
}

/// Whether `path` holds an unencrypted database. A missing or empty file
/// does not: it becomes an encrypted one when opened with a key.
pub(super) fn is_plaintext(path: &Path) -> Result<bool> {
    let mut header = [0; PLAINTEXT_HEADER.len()];
    match File::open(path).and_then(|mut file| file.read_exact(&mut header)) {
        Ok(()) => Ok(&header == PLAINTEXT_HEADER),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::UnexpectedEof
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(error.into()),
    }
}

/// Replaces the unencrypted database at `path` with an encrypted copy. The
/// original stays untouched until the copy is complete and checked, so an
/// interruption leaves the history as it was.
pub(super) fn encrypt(path: &Path, key: &DatabaseKey) -> Result<()> {
    let copy = sibling(path, "-encrypting");
    remove_if_present(&copy)?;
    let schema_version = export(path, &copy, key)?;
    verify(&copy, key, schema_version)?;
    // The write-ahead log was emptied into the file before the export; a
    // stale one next to the encrypted file would be replayed into it.
    remove_if_present(&sibling(path, "-wal"))?;
    remove_if_present(&sibling(path, "-shm"))?;
    fs::rename(&copy, path)?;
    Ok(())
}

/// Copies the database at `path` into a new encrypted file at `copy`, and
/// returns its schema version, which the copy must keep.
fn export(path: &Path, copy: &Path, key: &DatabaseKey) -> Result<i64> {
    let copy_name = copy.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "the data folder's path is not valid Unicode",
        )
    })?;
    let plain = Connection::open(path)?;
    plain.busy_timeout(super::BUSY_TIMEOUT)?;
    plain.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    let schema_version: i64 = plain.pragma_query_value(None, "user_version", |row| row.get(0))?;
    plain.execute(
        &format!("ATTACH DATABASE ?1 AS {COPY_SCHEMA} KEY ?2"),
        params![copy_name, key.raw()],
    )?;
    plain.query_row(
        &format!("SELECT sqlcipher_export('{COPY_SCHEMA}')"),
        [],
        |_| Ok(()),
    )?;
    // `sqlcipher_export` copies the data, not the header's version number
    // the migrations are tracked in.
    plain.pragma_update(Some(COPY_SCHEMA), "user_version", schema_version)?;
    plain.execute(&format!("DETACH DATABASE {COPY_SCHEMA}"), [])?;
    Ok(schema_version)
}

/// Opens the encrypted copy with its key and checks it whole.
fn verify(copy: &Path, key: &DatabaseKey, schema_version: i64) -> Result<()> {
    let encrypted = Connection::open(copy)?;
    unlock(&encrypted, key)?;
    check_readable(&encrypted)?;
    let check: String = encrypted.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    let copied_version: i64 =
        encrypted.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if check != "ok" || copied_version != schema_version {
        return Err(Error::EncryptionFailed(format!(
            "the encrypted copy did not check out: {check}, version {copied_version}"
        )));
    }
    Ok(())
}

/// `path` with `suffix` appended to its file name, as SQLite names its
/// `-wal` and `-shm` files.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
