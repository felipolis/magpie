use std::collections::HashSet;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// The global shortcut that opens Magpie until the user picks another one.
pub const DEFAULT_SHORTCUT: &str = "Alt+Shift+V";
const DEFAULT_HISTORY_LIMIT: u32 = 1_000;
const DEFAULT_RETENTION_DAYS: u32 = 30;

/// How many unpinned clips the history may hold.
pub const HISTORY_LIMIT_RANGE: RangeInclusive<u32> = 10..=10_000;
/// How many days unpinned clips may be kept, when an age limit is set.
pub const RETENTION_DAYS_RANGE: RangeInclusive<u32> = 1..=3_650;
/// How long secrets stay in the history when they are forgotten soon.
pub const SECRET_LIFETIME_MINUTES: u32 = 5;

/// Everything the user can configure. Stored as one JSON document, so a
/// setting added later falls back to its default in older databases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is an independent switch in the settings window"
)]
pub struct Settings {
    /// The global shortcut, in the accelerator syntax of the desktop shell.
    pub shortcut: String,
    pub history_limit: u32,
    /// Unpinned clips older than this many days are removed; `None` keeps them.
    pub retention_days: Option<u32>,
    pub theme: Theme,
    pub capture_paused: bool,
    pub ignored_apps: Vec<IgnoredApp>,
    /// What picking a clip does, unless the user asks for the other action.
    pub pick_action: PickAction,
    /// Whether the magpie sits on the screen, ready to be clicked.
    pub show_widget: bool,
    /// What happens to passwords, keys, card numbers and other secrets.
    pub secrets: SecretHandling,
    /// Whether Magpie looks for newer versions on its own.
    pub check_for_updates: bool,
    /// Whether copied images are read, so searching finds their text.
    pub read_image_text: bool,
    /// Whether clips can be found by what they mean.
    pub search_by_meaning: bool,
    /// Which assistant rewrites texts and describes images, if any.
    pub assistant: AssistantChoice,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: DEFAULT_SHORTCUT.to_owned(),
            history_limit: DEFAULT_HISTORY_LIMIT,
            retention_days: Some(DEFAULT_RETENTION_DAYS),
            theme: Theme::System,
            capture_paused: false,
            ignored_apps: Vec::new(),
            pick_action: PickAction::Paste,
            show_widget: true,
            secrets: SecretHandling::ForgetSoon,
            check_for_updates: true,
            // Both download models, so the user turns them on.
            read_image_text: false,
            search_by_meaning: false,
            assistant: AssistantChoice::Off,
        }
    }
}

impl Settings {
    /// Checks every value is within the range the history supports.
    ///
    /// # Errors
    /// Returns [`Error::InvalidSettings`] naming the first invalid value.
    pub fn validate(&self) -> Result<()> {
        if self.shortcut.trim().is_empty() {
            return Err(invalid("the shortcut cannot be empty"));
        }
        if !HISTORY_LIMIT_RANGE.contains(&self.history_limit) {
            return Err(invalid(format!(
                "the history limit must be between {} and {}",
                HISTORY_LIMIT_RANGE.start(),
                HISTORY_LIMIT_RANGE.end()
            )));
        }
        if self
            .retention_days
            .is_some_and(|days| !RETENTION_DAYS_RANGE.contains(&days))
        {
            return Err(invalid(format!(
                "the retention must be between {} and {} days",
                RETENTION_DAYS_RANGE.start(),
                RETENTION_DAYS_RANGE.end()
            )));
        }
        let mut identities = HashSet::new();
        if !self
            .ignored_apps
            .iter()
            .all(|app| identities.insert(app.identity.as_str()))
        {
            return Err(invalid("an application is ignored twice"));
        }
        Ok(())
    }

    /// Whether copies from this application must not be recorded.
    #[must_use]
    pub fn ignores(&self, identity: &str) -> bool {
        self.ignored_apps.iter().any(|app| app.identity == identity)
    }
}

fn invalid(reason: impl Into<String>) -> Error {
    Error::InvalidSettings(reason.into())
}

/// What happens to copies Magpie recognises as secrets. They are always
/// hidden in lists until the user reveals one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SecretHandling {
    /// Kept for [`SECRET_LIFETIME_MINUTES`], long enough to paste them again.
    #[default]
    ForgetSoon,
    /// Never written to the history.
    DontSave,
    /// Kept like any other copy.
    Keep,
}

/// Which assistant model runs, the larger one being better and heavier.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantChoice {
    #[default]
    Off,
    /// The smaller model, for computers with less memory.
    Light,
    Standard,
}

/// The color scheme of the interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    /// Follow the operating system.
    #[default]
    System,
    Light,
    Dark,
}

/// What happens when the user picks a clip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PickAction {
    /// Put it on the clipboard and paste it into the app the user was in.
    #[default]
    Paste,
    /// Only put it on the clipboard.
    Copy,
}

/// An application whose copies Magpie never records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredApp {
    pub identity: String,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ignored(identity: &str) -> IgnoredApp {
        IgnoredApp {
            identity: identity.into(),
            name: identity.into(),
        }
    }

    #[test]
    fn defaults_are_valid() {
        Settings::default().validate().expect("defaults are valid");
    }

    #[test]
    fn out_of_range_values_are_rejected() {
        let cases = [
            Settings {
                shortcut: "  ".into(),
                ..Settings::default()
            },
            Settings {
                history_limit: HISTORY_LIMIT_RANGE.end() + 1,
                ..Settings::default()
            },
            Settings {
                retention_days: Some(0),
                ..Settings::default()
            },
            Settings {
                ignored_apps: vec![ignored("app"), ignored("app")],
                ..Settings::default()
            },
        ];
        for settings in cases {
            assert!(settings.validate().is_err(), "{settings:?}");
        }
    }

    #[test]
    fn keeping_clips_forever_is_valid() {
        Settings {
            retention_days: None,
            ..Settings::default()
        }
        .validate()
        .expect("no age limit is valid");
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let settings: Settings =
            serde_json::from_str(r#"{ "historyLimit": 50 }"#).expect("partial document");
        assert_eq!(settings.history_limit, 50);
        assert_eq!(settings.shortcut, DEFAULT_SHORTCUT);
        assert_eq!(settings.pick_action, PickAction::Paste);
        assert!(settings.show_widget);
    }

    #[test]
    fn ignored_apps_are_matched_by_identity() {
        let settings = Settings {
            ignored_apps: vec![ignored("C:\\Apps\\vault.exe")],
            ..Settings::default()
        };
        assert!(settings.ignores("C:\\Apps\\vault.exe"));
        assert!(!settings.ignores("C:\\Apps\\editor.exe"));
    }
}
