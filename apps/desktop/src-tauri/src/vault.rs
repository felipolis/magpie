//! The history's encryption key and where it is kept: the operating
//! system's credential store (Windows Credential Manager, the macOS
//! keychain, or a Secret Service such as GNOME Keyring on Linux).

use std::path::{Path, PathBuf};

use magpie_core::{DatabaseKey, History, Timestamp};

use crate::error::SetupError;

/// The credential's name, under the app's identifier.
const KEY_NAME: &str = "history-key";

/// Why the credential store could not give the history its key.
#[derive(Debug, thiserror::Error)]
pub(crate) enum VaultError {
    #[error(transparent)]
    Store(#[from] keyring::Error),

    #[error("the stored key is not one Magpie made")]
    Malformed,

    #[error(transparent)]
    Key(#[from] magpie_core::Error),
}

/// Opens the history, encrypted with the key kept for `service` (the app's
/// identifier). Returns it and whether it is encrypted: without a credential
/// store, which some Linux systems lack, it stays unencrypted.
///
/// A history encrypted with a key that is gone, because the credential was
/// deleted, can never be read again. It is set aside, not deleted, and a new
/// history begins.
pub(crate) fn open_history(service: &str, path: &Path) -> Result<(History, bool), SetupError> {
    let key = match history_key(service) {
        Ok(key) => key,
        Err(error) => {
            tracing::warn!(%error, "no credential store: the history stays unencrypted");
            return match History::open(path, None) {
                Err(magpie_core::Error::Unreadable) => Err(SetupError::Locked(error)),
                history => Ok((history?, false)),
            };
        }
    };
    match History::open(path, Some(&key)) {
        Err(magpie_core::Error::Unreadable) => {
            let kept = set_aside(path)?;
            tracing::warn!(
                kept = %kept.display(),
                "the history's key is gone: it was set aside and a new history begun"
            );
            Ok((History::open(path, Some(&key))?, true))
        }
        history => Ok((history?, true)),
    }
}

/// The history's key, made and stored the first time.
fn history_key(service: &str) -> Result<DatabaseKey, VaultError> {
    let entry = keyring::Entry::new(service, KEY_NAME)?;
    match entry.get_secret() {
        Ok(bytes) => DatabaseKey::from_bytes(&bytes).ok_or(VaultError::Malformed),
        Err(keyring::Error::NoEntry) => {
            let key = DatabaseKey::generate()?;
            entry.set_secret(key.as_bytes())?;
            Ok(key)
        }
        Err(error) => Err(error.into()),
    }
}

/// Renames the history file, with SQLite's files beside it, out of the way.
/// Returns the new name.
fn set_aside(path: &Path) -> std::io::Result<PathBuf> {
    let suffix = format!(".unreadable-{}", Timestamp::now().as_millis());
    let with = |path: &Path, ending: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(ending);
        PathBuf::from(name)
    };
    for companion in ["-wal", "-shm"] {
        let file = with(path, companion);
        if file.exists() {
            std::fs::rename(&file, with(&with(path, &suffix), companion))?;
        }
    }
    let kept = with(path, &suffix);
    std::fs::rename(path, &kept)?;
    Ok(kept)
}
