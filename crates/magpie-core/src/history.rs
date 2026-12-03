mod index;

pub use index::{PendingVector, Relevance, VectorInput, VectorSource};

use std::path::{Path, PathBuf};

use magpie_detect::{content_type, sensitive};
use rusqlite::Connection;

use crate::capture::{Capture, ClipboardContent, PngImage};
use crate::classify::{classify, file_name, truncate_chars};
use crate::clip::{ClipDetail, ClipId, ClipKind, ClipSummary, FileEntry, SourceId, SourceSummary};
use crate::error::Result;
use crate::query::ClipQuery;
use crate::settings::{SECRET_LIFETIME_MINUTES, SecretHandling, Settings};
use crate::storage::encryption::DatabaseKey;
use crate::storage::{Database, clips, settings as stored_settings, sources};
use crate::thumbnail::thumbnail;
use crate::time::Timestamp;

/// Copies larger than this are not recorded, to keep the database small.
const MAX_CLIP_BYTES: u64 = 64 * 1024 * 1024;
/// Longest text sent to the preview, in characters.
const PREVIEW_TEXT_MAX_CHARS: usize = 20_000;
/// Formatted previews of larger HTML are skipped; the plain text is shown.
const PREVIEW_HTML_MAX_BYTES: usize = 512 * 1024;

/// What happened to a capture handed to [`History::record`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordOutcome {
    /// New content, now at the top of the history.
    Added(ClipId),
    /// Content already in the history, moved back to the top.
    Refreshed(ClipId),
    Skipped(SkipReason),
}

/// Why a capture was not recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// The user paused capturing.
    Paused,
    /// The source application is on the user's ignore list.
    IgnoredApp,
    /// Nothing Magpie can keep, such as blank text or an unknown format.
    Empty,
    TooLarge,
    /// A secret, which the user asked Magpie never to save.
    Secret,
}

/// The clipboard history: every rule about what is kept, and for how long.
#[derive(Debug)]
pub struct History {
    database: Database,
    settings: Settings,
}

impl History {
    /// Opens the history stored at `path`, creating it on first use. With a
    /// key the file is encrypted, and a history saved unencrypted is
    /// encrypted first.
    ///
    /// # Errors
    /// Returns [`crate::Error::Unreadable`] when the file is encrypted with
    /// another key, or encrypted and opened without one. Also fails when the
    /// file cannot be opened, encrypted or migrated, or holds settings that
    /// cannot be read.
    pub fn open(path: &Path, key: Option<&DatabaseKey>) -> Result<Self> {
        Self::load(Database::open(path, key)?)
    }

    /// A history that lives in memory only.
    ///
    /// # Errors
    /// Fails only if SQLite cannot allocate the database.
    pub fn open_in_memory() -> Result<Self> {
        Self::load(Database::open_in_memory()?)
    }

    fn load(mut database: Database) -> Result<Self> {
        let settings = stored_settings::load(database.connection())?.unwrap_or_default();
        detect_existing(&mut database)?;
        Ok(Self { database, settings })
    }

    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Validates and saves new settings, then applies the retention they set.
    ///
    /// # Errors
    /// Returns [`crate::Error::InvalidSettings`] for out-of-range values.
    pub fn update_settings(&mut self, settings: Settings, now: Timestamp) -> Result<()> {
        settings.validate()?;
        let transaction = self.database.transaction()?;
        stored_settings::save(&transaction, &settings)?;
        apply_retention(&transaction, &settings, now)?;
        transaction.commit()?;
        self.settings = settings;
        Ok(())
    }

    /// Records a clipboard change, unless the settings say otherwise.
    ///
    /// # Errors
    /// Fails when the database cannot be written or an image cannot be
    /// scaled for its thumbnail.
    pub fn record(&mut self, capture: Capture, now: Timestamp) -> Result<RecordOutcome> {
        if self.settings.capture_paused {
            return Ok(RecordOutcome::Skipped(SkipReason::Paused));
        }
        if capture
            .source
            .as_ref()
            .is_some_and(|app| self.settings.ignores(&app.identity))
        {
            return Ok(RecordOutcome::Skipped(SkipReason::IgnoredApp));
        }
        let Some(draft) = classify(capture.content) else {
            return Ok(RecordOutcome::Skipped(SkipReason::Empty));
        };
        if draft.sensitive.is_some() && self.settings.secrets == SecretHandling::DontSave {
            return Ok(RecordOutcome::Skipped(SkipReason::Secret));
        }
        if draft.size_bytes() > MAX_CLIP_BYTES {
            return Ok(RecordOutcome::Skipped(SkipReason::TooLarge));
        }

        let transaction = self.database.transaction()?;
        let source = capture
            .source
            .map(|app| sources::upsert(&transaction, &app))
            .transpose()?;
        let outcome =
            if let Some(id) = clips::find_by_fingerprint(&transaction, &draft.fingerprint)? {
                clips::refresh(&transaction, id, &draft, source, now)?;
                RecordOutcome::Refreshed(id)
            } else {
                let thumbnail = draft.image.as_ref().map(thumbnail).transpose()?.flatten();
                let id = clips::insert(&transaction, &draft, source, thumbnail.as_deref(), now)?;
                RecordOutcome::Added(id)
            };
        apply_retention(&transaction, &self.settings, now)?;
        transaction.commit()?;
        Ok(outcome)
    }

    /// Removes clips the retention settings no longer allow, returning how
    /// many were removed. Recording does this already; call it periodically
    /// so the age limit also applies while nothing is copied.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn apply_retention(&mut self, now: Timestamp) -> Result<usize> {
        let transaction = self.database.transaction()?;
        let removed = apply_retention(&transaction, &self.settings, now)?;
        transaction.commit()?;
        Ok(removed)
    }

    /// A page of the history, most recently copied first.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn list(&self, query: &ClipQuery) -> Result<Vec<ClipSummary>> {
        clips::list(self.connection(), query)
    }

    /// Everything needed to preview one clip.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn detail(&self, id: ClipId) -> Result<ClipDetail> {
        let summary = clips::summary(self.connection(), id)?;
        let payload = clips::payload(self.connection(), id)?;
        let text_truncated = payload
            .text
            .as_ref()
            .is_some_and(|text| text.chars().count() > PREVIEW_TEXT_MAX_CHARS);
        let files = payload
            .files
            .iter()
            .map(|path| {
                let path_buf = PathBuf::from(path);
                FileEntry {
                    name: file_name(&path_buf),
                    exists: path_buf.exists(),
                    path: path.clone(),
                }
            })
            .collect();
        Ok(ClipDetail {
            summary,
            text: payload
                .text
                .map(|text| truncate_chars(&text, PREVIEW_TEXT_MAX_CHARS).to_owned()),
            text_truncated,
            html: payload
                .html
                .filter(|html| html.len() <= PREVIEW_HTML_MAX_BYTES),
            files,
            image_text: self.image_text(id)?,
            image_description: self.image_description(id)?,
        })
    }

    /// The formats to put back on the clipboard. With `plain_text_only`, a
    /// clip that has text gives only its text, without formatting.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn content(&self, id: ClipId, plain_text_only: bool) -> Result<ClipboardContent> {
        let payload = clips::payload(self.connection(), id)?;
        if plain_text_only && let Some(text) = payload.text {
            return Ok(ClipboardContent::plain_text(text));
        }
        Ok(ClipboardContent {
            text: payload.text,
            html: payload.html,
            rtf: payload.rtf,
            image: payload.image_png.map(PngImage::from_png).transpose()?,
            files: payload.files.into_iter().map(PathBuf::from).collect(),
        })
    }

    /// Moves a clip to the top after Magpie copied it back.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn mark_copied(&mut self, id: ClipId, now: Timestamp) -> Result<()> {
        clips::mark_copied(self.connection(), id, now)
    }

    /// Pins a clip, protecting it from retention, or unpins it.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn set_pinned(&mut self, id: ClipId, pinned: bool) -> Result<()> {
        clips::set_pinned(self.connection(), id, pinned)
    }

    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn delete(&mut self, id: ClipId) -> Result<()> {
        let transaction = self.database.transaction()?;
        clips::delete(&transaction, id)?;
        sources::remove_unused(&transaction)?;
        transaction.commit()?;
        Ok(())
    }

    /// Removes every clip except the pinned ones, returning how many went.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn clear(&mut self) -> Result<usize> {
        let transaction = self.database.transaction()?;
        let removed = clips::delete_unpinned(&transaction)?;
        sources::remove_unused(&transaction)?;
        transaction.commit()?;
        Ok(removed)
    }

    /// Applications that have clips in the history.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn sources(&self) -> Result<Vec<SourceSummary>> {
        sources::list(self.connection())
    }

    /// The PNG of an image clip, `None` for other kinds.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn image(&self, id: ClipId) -> Result<Option<Vec<u8>>> {
        clips::image(self.connection(), id)
    }

    /// A list-sized PNG of an image clip, `None` for other kinds.
    ///
    /// # Errors
    /// Returns [`crate::Error::ClipNotFound`] for an unknown id.
    pub fn thumbnail(&self, id: ClipId) -> Result<Option<Vec<u8>>> {
        clips::thumbnail(self.connection(), id)
    }

    /// The icon of a source application, when one was captured.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn source_icon(&self, id: SourceId) -> Result<Option<Vec<u8>>> {
        sources::icon(self.connection(), id)
    }

    fn connection(&self) -> &Connection {
        self.database.connection()
    }
}

fn apply_retention(connection: &Connection, settings: &Settings, now: Timestamp) -> Result<usize> {
    let cutoff = settings.retention_days.map(|days| now.days_before(days));
    let mut removed = clips::enforce_retention(connection, settings.history_limit, cutoff)?;
    if settings.secrets == SecretHandling::ForgetSoon {
        removed += clips::forget_secrets(connection, now.minutes_before(SECRET_LIFETIME_MINUTES))?;
    }
    sources::remove_unused(connection)?;
    Ok(removed)
}

/// Examines the clips recorded before detection existed, once.
fn detect_existing(database: &mut Database) -> Result<()> {
    let transaction = database.transaction()?;
    for (id, kind, text) in clips::undetected(&transaction)? {
        let detected_type = (kind == ClipKind::Text)
            .then(|| content_type(&text))
            .flatten();
        clips::set_detection(&transaction, id, detected_type, sensitive(&text))?;
    }
    clips::mark_textless_detected(&transaction)?;
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::SourceApp;
    use crate::clip::ClipKind;
    use crate::error::Error;
    use crate::query::ClipFilter;
    use crate::settings::IgnoredApp;
    use magpie_detect::{ContentType, Sensitive};

    const MINUTE: i64 = 60_000;
    const NO_SUMMARIES: [&str; 0] = [];
    const NO_KINDS: [ClipKind; 0] = [];
    const NO_SOURCES: [SourceSummary; 0] = [];

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(minutes * MINUTE)
    }

    fn history() -> History {
        History::open_in_memory().expect("history opens")
    }

    fn text(value: &str) -> Capture {
        Capture {
            content: ClipboardContent::plain_text(value),
            source: None,
        }
    }

    fn from_app(value: &str, app: &str) -> Capture {
        Capture {
            source: Some(SourceApp {
                identity: format!("/apps/{app}"),
                name: app.to_owned(),
                icon: None,
            }),
            ..text(value)
        }
    }

    fn image(width: u32, height: u32) -> Capture {
        let pixels = usize::try_from(width * height).expect("small image");
        Capture {
            content: ClipboardContent {
                image: Some(
                    PngImage::from_rgba(width, height, vec![128; pixels * 4]).expect("valid"),
                ),
                ..ClipboardContent::default()
            },
            source: None,
        }
    }

    fn added(outcome: RecordOutcome) -> ClipId {
        match outcome {
            RecordOutcome::Added(id) => id,
            other => panic!("expected a new clip, got {other:?}"),
        }
    }

    fn search(history: &History, search: &str) -> Vec<String> {
        history
            .list(&ClipQuery {
                search: search.into(),
                ..ClipQuery::first_page(100)
            })
            .expect("list")
            .into_iter()
            .map(|clip| clip.summary)
            .collect()
    }

    fn filtered(history: &History, filter: ClipFilter) -> Vec<ClipKind> {
        history
            .list(&ClipQuery {
                filter,
                ..ClipQuery::first_page(100)
            })
            .expect("list")
            .into_iter()
            .map(|clip| clip.kind)
            .collect()
    }

    #[test]
    fn new_content_is_listed_newest_first() {
        let mut history = history();
        history.record(text("first"), at(1)).expect("record");
        history.record(text("second"), at(2)).expect("record");

        assert_eq!(search(&history, ""), ["second", "first"]);
    }

    #[test]
    fn copying_the_same_content_again_moves_it_to_the_top() {
        let mut history = history();
        let id = added(history.record(text("same"), at(1)).expect("record"));
        history.record(text("other"), at(2)).expect("record");

        let outcome = history.record(text("same"), at(3)).expect("record");

        assert_eq!(outcome, RecordOutcome::Refreshed(id));
        let clips = history.list(&ClipQuery::first_page(10)).expect("list");
        assert_eq!(clips.len(), 2);
        assert_eq!(clips[0].id, id);
        assert_eq!(clips[0].copy_count, 2);
        assert_eq!(clips[0].created_at, at(1));
        assert_eq!(clips[0].copied_at, at(3));
    }

    #[test]
    fn a_refresh_without_a_known_source_keeps_the_previous_one() {
        let mut history = history();
        history
            .record(from_app("note", "Editor"), at(1))
            .expect("record");
        history.record(text("note"), at(2)).expect("record");

        let clips = history.list(&ClipQuery::first_page(10)).expect("list");
        assert_eq!(
            clips[0].source.as_ref().map(|s| s.name.as_str()),
            Some("Editor")
        );
    }

    #[test]
    fn nothing_is_recorded_while_paused() {
        let mut history = history();
        history
            .update_settings(
                Settings {
                    capture_paused: true,
                    ..Settings::default()
                },
                at(0),
            )
            .expect("settings");

        let outcome = history.record(text("secret"), at(1)).expect("record");

        assert_eq!(outcome, RecordOutcome::Skipped(SkipReason::Paused));
        assert_eq!(search(&history, ""), NO_SUMMARIES);
    }

    #[test]
    fn ignored_applications_are_not_recorded() {
        let mut history = history();
        history
            .update_settings(
                Settings {
                    ignored_apps: vec![IgnoredApp {
                        identity: "/apps/Vault".into(),
                        name: "Vault".into(),
                    }],
                    ..Settings::default()
                },
                at(0),
            )
            .expect("settings");

        let outcome = history
            .record(from_app("hunter2", "Vault"), at(1))
            .expect("record");

        assert_eq!(outcome, RecordOutcome::Skipped(SkipReason::IgnoredApp));
    }

    #[test]
    fn blank_copies_are_skipped() {
        let outcome = history().record(text("   "), at(1)).expect("record");
        assert_eq!(outcome, RecordOutcome::Skipped(SkipReason::Empty));
    }

    #[test]
    fn search_finds_any_part_of_a_word_ignoring_case_and_accents() {
        let mut history = history();
        history
            .record(text("Reunião de planejamento"), at(1))
            .expect("record");
        history
            .record(text("Lista de compras"), at(2))
            .expect("record");

        assert_eq!(search(&history, "REUNIAO"), ["Reunião de planejamento"]);
        assert_eq!(search(&history, "neja"), ["Reunião de planejamento"]);
    }

    #[test]
    fn every_search_term_must_match() {
        let mut history = history();
        history
            .record(text("quarterly report draft"), at(1))
            .expect("record");
        history
            .record(text("quarterly budget"), at(2))
            .expect("record");

        assert_eq!(
            search(&history, "report quarterly"),
            ["quarterly report draft"]
        );
    }

    #[test]
    fn short_terms_still_match() {
        let mut history = history();
        history.record(text("id 42"), at(1)).expect("record");
        history.record(text("nothing"), at(2)).expect("record");

        assert_eq!(search(&history, "42"), ["id 42"]);
    }

    #[test]
    fn search_matches_the_source_application() {
        let mut history = history();
        history
            .record(from_app("hello", "Terminal"), at(1))
            .expect("record");
        history
            .record(from_app("world", "Browser"), at(2))
            .expect("record");

        assert_eq!(search(&history, "termi"), ["hello"]);
    }

    #[test]
    fn search_treats_query_syntax_as_plain_text() {
        let mut history = history();
        history
            .record(text(r#"say "hi" OR NOT 100%"#), at(1))
            .expect("record");

        assert_eq!(search(&history, r#""hi" 100%"#).len(), 1);
        assert_eq!(search(&history, "absent"), NO_SUMMARIES);
    }

    #[test]
    fn filters_select_kinds_and_pins() {
        let mut history = history();
        history.record(text("plain"), at(1)).expect("record");
        history
            .record(text("https://example.com"), at(2))
            .expect("record");
        let picture = added(history.record(image(4, 4), at(3)).expect("record"));
        history.set_pinned(picture, true).expect("pin");

        assert_eq!(filtered(&history, ClipFilter::Text), [ClipKind::Text]);
        assert_eq!(filtered(&history, ClipFilter::Links), [ClipKind::Link]);
        assert_eq!(filtered(&history, ClipFilter::Images), [ClipKind::Image]);
        assert_eq!(filtered(&history, ClipFilter::Pinned), [ClipKind::Image]);
        assert_eq!(filtered(&history, ClipFilter::Files), NO_KINDS);
    }

    #[test]
    fn pages_continue_where_the_previous_one_ended() {
        let mut history = history();
        for minute in 1..=5 {
            history
                .record(text(&format!("clip {minute}")), at(minute))
                .expect("record");
        }

        let second_page = history
            .list(&ClipQuery {
                offset: 2,
                ..ClipQuery::first_page(2)
            })
            .expect("list");

        let summaries: Vec<_> = second_page.into_iter().map(|clip| clip.summary).collect();
        assert_eq!(summaries, ["clip 3", "clip 2"]);
    }

    #[test]
    fn the_history_limit_keeps_the_newest_unpinned_clips() {
        let mut history = history();
        let limit = *crate::settings::HISTORY_LIMIT_RANGE.start();
        history
            .update_settings(
                Settings {
                    history_limit: limit,
                    ..Settings::default()
                },
                at(0),
            )
            .expect("settings");
        let pinned = added(history.record(text("keep me"), at(1)).expect("record"));
        history.set_pinned(pinned, true).expect("pin");

        for minute in 2..=i64::from(limit) + 5 {
            history
                .record(text(&format!("clip {minute}")), at(minute))
                .expect("record");
        }

        let clips = history.list(&ClipQuery::first_page(100)).expect("list");
        assert_eq!(clips.len(), usize::try_from(limit).expect("small") + 1);
        assert!(clips.iter().any(|clip| clip.id == pinned));
        assert!(!clips.iter().any(|clip| clip.summary == "clip 2"));
    }

    #[test]
    fn clips_older_than_the_retention_are_removed() {
        let mut history = history();
        history.record(text("old"), at(0)).expect("record");
        let day = 24 * 60;

        history.record(text("new"), at(31 * day)).expect("record");

        assert_eq!(search(&history, ""), ["new"]);
    }

    #[test]
    fn retention_applies_without_new_copies() {
        let mut history = history();
        history.record(text("old"), at(0)).expect("record");

        let removed = history
            .apply_retention(at(31 * 24 * 60))
            .expect("retention");

        assert_eq!(removed, 1);
    }

    #[test]
    fn clear_keeps_pinned_clips_and_forgets_unused_sources() {
        let mut history = history();
        let pinned = added(history.record(text("pinned"), at(1)).expect("record"));
        history.set_pinned(pinned, true).expect("pin");
        history
            .record(from_app("loose", "Editor"), at(2))
            .expect("record");

        assert_eq!(history.clear().expect("clear"), 1);

        assert_eq!(search(&history, ""), ["pinned"]);
        assert_eq!(history.sources().expect("sources"), NO_SOURCES);
        assert_eq!(search(&history, "loose"), NO_SUMMARIES);
    }

    #[test]
    fn deleted_clips_leave_the_search_index() {
        let mut history = history();
        let id = added(history.record(text("remove me"), at(1)).expect("record"));

        history.delete(id).expect("delete");

        assert_eq!(search(&history, "remove"), NO_SUMMARIES);
        assert!(matches!(history.delete(id), Err(Error::ClipNotFound(_))));
    }

    #[test]
    fn marking_a_clip_copied_moves_it_to_the_top() {
        let mut history = history();
        let first = added(history.record(text("first"), at(1)).expect("record"));
        history.record(text("second"), at(2)).expect("record");

        history.mark_copied(first, at(3)).expect("mark");

        assert_eq!(search(&history, ""), ["first", "second"]);
    }

    #[test]
    fn content_round_trips_every_kept_format() {
        let mut history = history();
        let id = added(
            history
                .record(
                    Capture {
                        content: ClipboardContent {
                            text: Some("bold".into()),
                            html: Some("<b>bold</b>".into()),
                            rtf: Some(b"{\\rtf1 bold}".to_vec()),
                            ..ClipboardContent::default()
                        },
                        source: None,
                    },
                    at(1),
                )
                .expect("record"),
        );

        let full = history.content(id, false).expect("content");
        let plain = history.content(id, true).expect("content");

        assert_eq!(full.html.as_deref(), Some("<b>bold</b>"));
        assert_eq!(full.rtf.as_deref(), Some(b"{\\rtf1 bold}".as_slice()));
        assert_eq!(plain, ClipboardContent::plain_text("bold"));
    }

    #[test]
    fn large_images_get_a_thumbnail_and_keep_the_original() {
        let mut history = history();
        let id = added(history.record(image(1_000, 500), at(1)).expect("record"));

        let thumbnail =
            PngImage::from_png(history.thumbnail(id).expect("ok").expect("thumb")).expect("png");
        let original =
            PngImage::from_png(history.image(id).expect("ok").expect("image")).expect("png");

        assert!(thumbnail.width() < original.width());
        assert_eq!((original.width(), original.height()), (1_000, 500));
        let detail = history.detail(id).expect("detail");
        assert_eq!(detail.summary.kind, ClipKind::Image);
        assert_eq!(detail.summary.image.map(|size| size.width), Some(1_000));
    }

    #[test]
    fn files_report_whether_they_still_exist() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let present = folder.path().join("present.txt");
        std::fs::write(&present, "data").expect("write");
        let missing = folder.path().join("missing.txt");
        let mut history = history();
        let id = added(
            history
                .record(
                    Capture {
                        content: ClipboardContent {
                            files: vec![present, missing],
                            ..ClipboardContent::default()
                        },
                        source: None,
                    },
                    at(1),
                )
                .expect("record"),
        );

        let detail = history.detail(id).expect("detail");

        let states: Vec<_> = detail
            .files
            .iter()
            .map(|f| (f.name.as_str(), f.exists))
            .collect();
        assert_eq!(states, [("present.txt", true), ("missing.txt", false)]);
        assert_eq!(detail.summary.summary, "present.txt, missing.txt");
    }

    #[test]
    fn long_text_previews_are_truncated() {
        let mut history = history();
        let long = "a".repeat(PREVIEW_TEXT_MAX_CHARS + 1);
        let id = added(history.record(text(&long), at(1)).expect("record"));

        let detail = history.detail(id).expect("detail");

        assert!(detail.text_truncated);
        assert_eq!(
            detail.text.map(|text| text.len()),
            Some(PREVIEW_TEXT_MAX_CHARS)
        );
    }

    #[test]
    fn invalid_settings_are_not_saved() {
        let mut history = history();
        let invalid = Settings {
            history_limit: 0,
            ..Settings::default()
        };

        assert!(history.update_settings(invalid, at(0)).is_err());
        assert_eq!(history.settings(), &Settings::default());
    }

    #[test]
    fn settings_and_clips_persist_across_openings() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        {
            let mut history = History::open(&path, None).expect("opens");
            history.record(text("kept"), at(1)).expect("record");
            history
                .update_settings(
                    Settings {
                        history_limit: 42,
                        ..Settings::default()
                    },
                    at(1),
                )
                .expect("settings");
        }

        let reopened = History::open(&path, None).expect("reopens");

        assert_eq!(reopened.settings().history_limit, 42);
        assert_eq!(search(&reopened, ""), ["kept"]);
    }

    fn key() -> DatabaseKey {
        DatabaseKey::generate().expect("random key")
    }

    fn is_plain_sqlite(path: &Path) -> bool {
        std::fs::read(path)
            .expect("readable")
            .starts_with(b"SQLite format 3\0")
    }

    #[test]
    fn a_history_opened_with_a_key_is_encrypted_on_disk() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        let key = key();
        {
            let mut history = History::open(&path, Some(&key)).expect("opens");
            history
                .record(text("a private note"), at(1))
                .expect("record");
        }

        assert!(!is_plain_sqlite(&path));
        let reopened = History::open(&path, Some(&key)).expect("reopens");
        assert_eq!(search(&reopened, ""), ["a private note"]);
    }

    #[test]
    fn an_unencrypted_history_is_encrypted_when_opened_with_a_key() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        {
            let mut history = History::open(&path, None).expect("opens");
            history.record(text("from before"), at(1)).expect("record");
            history
                .update_settings(
                    Settings {
                        history_limit: 42,
                        ..Settings::default()
                    },
                    at(1),
                )
                .expect("settings");
        }
        let key = key();

        let encrypted = History::open(&path, Some(&key)).expect("encrypts");

        assert!(!is_plain_sqlite(&path));
        assert_eq!(encrypted.settings().history_limit, 42);
        assert_eq!(search(&encrypted, ""), ["from before"]);
        drop(encrypted);
        // Reopening applies no migration twice: the schema version came along.
        let reopened = History::open(&path, Some(&key)).expect("reopens");
        assert_eq!(search(&reopened, ""), ["from before"]);
        let leftovers: Vec<_> = std::fs::read_dir(folder.path())
            .expect("listable")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.contains("encrypting"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    #[test]
    fn a_copy_left_by_an_interrupted_encryption_is_replaced() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        History::open(&path, None)
            .expect("opens")
            .record(text("kept"), at(1))
            .expect("record");
        std::fs::write(folder.path().join("history.sqlite3-encrypting"), b"half")
            .expect("leftover");

        let history = History::open(&path, Some(&key())).expect("encrypts");

        assert_eq!(search(&history, ""), ["kept"]);
    }

    #[test]
    fn an_encrypted_history_is_unreadable_without_its_key() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        History::open(&path, Some(&key())).expect("opens");

        assert!(matches!(
            History::open(&path, Some(&key())),
            Err(Error::Unreadable)
        ));
        assert!(matches!(History::open(&path, None), Err(Error::Unreadable)));
    }

    #[test]
    fn keys_round_trip_through_their_bytes_and_never_print() {
        let key = key();

        assert_eq!(DatabaseKey::from_bytes(key.as_bytes()), Some(key.clone()));
        assert_eq!(DatabaseKey::from_bytes(&[0; 16]), None);
        assert_eq!(format!("{key:?}"), "DatabaseKey(..)");
    }

    #[test]
    fn text_clips_record_what_they_are() {
        let mut history = history();
        let json = added(history.record(text(r#"{"a": 1}"#), at(0)).expect("record"));
        let link = added(
            history
                .record(text("https://example.com"), at(1))
                .expect("record"),
        );
        let plain = added(history.record(text("hello there"), at(2)).expect("record"));
        let type_of = |id| history.detail(id).expect("detail").summary.content_type;
        assert_eq!(type_of(json), Some(ContentType::Json));
        assert_eq!(type_of(link), None);
        assert_eq!(type_of(plain), None);
    }

    #[test]
    fn secrets_are_marked() {
        let mut history = history();
        let id = added(
            history
                .record(text("AKIAIOSFODNN7EXAMPLE"), at(0))
                .expect("record"),
        );
        assert_eq!(
            history.detail(id).expect("detail").summary.sensitive,
            Some(Sensitive::ApiKey)
        );
    }

    #[test]
    fn secrets_are_forgotten_soon_unless_pinned() {
        let mut history = history();
        let secret = added(
            history
                .record(text("4111 1111 1111 1111"), at(0))
                .expect("record"),
        );
        let pinned = added(
            history
                .record(text("529.982.247-25"), at(0))
                .expect("record"),
        );
        history.set_pinned(pinned, true).expect("pin");
        let kept = added(history.record(text("hello"), at(0)).expect("record"));

        let lifetime = i64::from(SECRET_LIFETIME_MINUTES);
        history
            .apply_retention(at(lifetime - 1))
            .expect("retention");
        assert!(history.detail(secret).is_ok());

        history
            .apply_retention(at(lifetime + 1))
            .expect("retention");
        assert!(matches!(
            history.detail(secret),
            Err(Error::ClipNotFound(_))
        ));
        assert!(history.detail(pinned).is_ok());
        assert!(history.detail(kept).is_ok());
    }

    #[test]
    fn secrets_can_be_skipped_or_kept() {
        let mut history = history();
        let mut settings = history.settings().clone();
        settings.secrets = SecretHandling::DontSave;
        history
            .update_settings(settings.clone(), at(0))
            .expect("settings");
        assert_eq!(
            history
                .record(text("Tr0ub4dor&3x!"), at(0))
                .expect("record"),
            RecordOutcome::Skipped(SkipReason::Secret)
        );

        settings.secrets = SecretHandling::Keep;
        history.update_settings(settings, at(0)).expect("settings");
        let id = added(
            history
                .record(text("Tr0ub4dor&3x!"), at(0))
                .expect("record"),
        );
        history.apply_retention(at(60)).expect("retention");
        assert!(history.detail(id).is_ok());
    }

    #[test]
    fn clips_from_before_detection_are_examined_when_the_history_opens() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("history.sqlite3");
        let id = {
            let mut history = History::open(&path, None).expect("history opens");
            let id = added(history.record(text("#1FA39A"), at(0)).expect("record"));
            history
                .connection()
                .execute(
                    "UPDATE clips SET content_type = NULL, detected = 0 WHERE id = ?1",
                    [id],
                )
                .expect("forget the detection");
            id
        };
        let history = History::open(&path, None).expect("history reopens");
        assert_eq!(
            history.detail(id).expect("detail").summary.content_type,
            Some(ContentType::Color)
        );
    }
}
