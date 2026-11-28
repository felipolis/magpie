//! Turns raw clipboard content into the clip Magpie stores.

use std::path::Path;

use magpie_detect::{ContentType, Sensitive, content_type, sensitive};
use url::Url;

use crate::capture::{ClipboardContent, PngImage};
use crate::clip::ClipKind;

/// Longest excerpt kept for lists, in characters.
const SUMMARY_MAX_CHARS: usize = 300;
/// Longest text indexed for search, in characters.
const SEARCH_TEXT_MAX_CHARS: usize = 100_000;
/// Separates file paths in the search index.
const PATH_SEPARATOR: &str = "\n";
/// Separates file names in a summary.
const NAME_SEPARATOR: &str = ", ";

/// A clip ready to be stored: its kind, display data and the formats kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClipDraft {
    pub kind: ClipKind,
    /// What a text clip is beyond being text, when a rule recognises it.
    pub content_type: Option<ContentType>,
    /// The kind of secret the clip holds, if any.
    pub sensitive: Option<Sensitive>,
    pub summary: String,
    pub search_text: String,
    /// Identifies the content, so copying it again does not duplicate it.
    pub fingerprint: [u8; 32],
    pub text: Option<String>,
    pub html: Option<String>,
    pub rtf: Option<Vec<u8>>,
    pub image: Option<PngImage>,
    pub files: Vec<String>,
}

impl ClipDraft {
    /// The bytes this clip occupies, counting every kept format.
    pub(crate) fn size_bytes(&self) -> u64 {
        let text = self.text.as_ref().map_or(0, String::len);
        let html = self.html.as_ref().map_or(0, String::len);
        let rtf = self.rtf.as_ref().map_or(0, Vec::len);
        let image = self.image.as_ref().map_or(0, |image| image.bytes().len());
        let files = self.files.iter().map(String::len).sum::<usize>();
        u64::try_from(text + html + rtf + image + files).unwrap_or(u64::MAX)
    }
}

/// Decides what a copy is and keeps the formats that matter for that kind.
///
/// Files win over everything else, since file managers also offer the names
/// as text. Text wins over images: spreadsheets and word processors attach a
/// rendered bitmap to copied text, and the text is what people want back.
/// Returns `None` when the copy holds nothing Magpie can keep.
pub(crate) fn classify(content: ClipboardContent) -> Option<ClipDraft> {
    if !content.files.is_empty() {
        return Some(files_draft(&content.files));
    }
    if let Some(text) = content.text.filter(|text| !text.trim().is_empty()) {
        return Some(text_draft(text, content.html, content.rtf));
    }
    content.image.map(image_draft)
}

fn files_draft(paths: &[std::path::PathBuf]) -> ClipDraft {
    let files: Vec<String> = paths
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let names: Vec<String> = paths.iter().map(|path| file_name(path)).collect();

    let mut hasher = fingerprint_hasher(ClipKind::Files);
    for file in &files {
        hasher.update(file.as_bytes());
        hasher.update(&[0]);
    }

    ClipDraft {
        kind: ClipKind::Files,
        content_type: None,
        sensitive: None,
        summary: excerpt(&names.join(NAME_SEPARATOR)),
        search_text: files.join(PATH_SEPARATOR),
        fingerprint: *hasher.finalize().as_bytes(),
        text: None,
        html: None,
        rtf: None,
        image: None,
        files,
    }
}

fn text_draft(text: String, html: Option<String>, rtf: Option<Vec<u8>>) -> ClipDraft {
    let kind = if is_link(&text) {
        ClipKind::Link
    } else {
        ClipKind::Text
    };
    // A link is already its own kind; anything more would repeat it.
    let content_type = (kind == ClipKind::Text)
        .then(|| content_type(&text))
        .flatten();
    let mut hasher = fingerprint_hasher(ClipKind::Text);
    hasher.update(text.as_bytes());

    ClipDraft {
        kind,
        content_type,
        sensitive: sensitive(&text),
        summary: excerpt(&text),
        search_text: truncate_chars(&text, SEARCH_TEXT_MAX_CHARS).to_owned(),
        fingerprint: *hasher.finalize().as_bytes(),
        html: html.filter(|html| !html.trim().is_empty()),
        rtf: rtf.filter(|rtf| !rtf.is_empty()),
        text: Some(text),
        image: None,
        files: Vec::new(),
    }
}

fn image_draft(image: PngImage) -> ClipDraft {
    let mut hasher = fingerprint_hasher(ClipKind::Image);
    hasher.update(image.pixel_digest());

    ClipDraft {
        kind: ClipKind::Image,
        content_type: None,
        sensitive: None,
        summary: String::new(),
        search_text: String::new(),
        fingerprint: *hasher.finalize().as_bytes(),
        text: None,
        html: None,
        rtf: None,
        image: Some(image),
        files: Vec::new(),
    }
}

/// Starts a digest for one family of content. Links and plain text share a
/// family because a link is only text that happens to be a URL.
fn fingerprint_hasher(kind: ClipKind) -> blake3::Hasher {
    let family: &[u8] = match kind {
        ClipKind::Text | ClipKind::Link => b"text",
        ClipKind::Image => b"image",
        ClipKind::Files => b"files",
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(family);
    hasher.update(&[0]);
    hasher
}

/// Whether the whole text is a single web address.
fn is_link(text: &str) -> bool {
    let candidate = text.trim();
    if candidate.chars().any(char::is_whitespace) {
        return false;
    }
    Url::parse(candidate)
        .is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host().is_some())
}

/// A single line with runs of whitespace collapsed, cut to the summary length.
fn excerpt(text: &str) -> String {
    let mut summary = String::new();
    let mut length = 0;
    for word in text.split_whitespace() {
        if length > 0 {
            if length == SUMMARY_MAX_CHARS {
                break;
            }
            summary.push(' ');
            length += 1;
        }
        for character in word.chars() {
            if length == SUMMARY_MAX_CHARS {
                return summary;
            }
            summary.push(character);
            length += 1;
        }
    }
    summary
}

/// The text up to a number of characters, never splitting one.
pub(crate) fn truncate_chars(text: &str, max_chars: usize) -> &str {
    text.char_indices()
        .nth(max_chars)
        .map_or(text, |(end, _)| &text[..end])
}

/// The last component of a path, or the whole path when it has none.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn text(value: &str) -> ClipboardContent {
        ClipboardContent::plain_text(value)
    }

    fn red_square() -> PngImage {
        PngImage::from_rgba(2, 2, [255, 0, 0, 255].repeat(4)).expect("valid pixels")
    }

    #[test]
    fn blank_copies_are_not_kept() {
        assert_eq!(classify(ClipboardContent::default()), None);
        assert_eq!(classify(text(" \n\t ")), None);
    }

    #[test]
    fn web_addresses_are_links() {
        let draft = classify(text("  https://example.com/path?q=1 \n")).expect("kept");
        assert_eq!(draft.kind, ClipKind::Link);
    }

    #[test]
    fn text_containing_an_address_is_still_text() {
        for value in [
            "see https://example.com",
            "mailto:someone@example.com",
            "example.com",
        ] {
            let draft = classify(text(value)).expect("kept");
            assert_eq!(draft.kind, ClipKind::Text, "{value}");
        }
    }

    #[test]
    fn files_win_over_the_text_file_managers_add() {
        let content = ClipboardContent {
            text: Some("report.pdf".into()),
            files: vec![PathBuf::from("/home/me/report.pdf")],
            ..ClipboardContent::default()
        };
        let draft = classify(content).expect("kept");
        assert_eq!(draft.kind, ClipKind::Files);
        assert_eq!(draft.summary, "report.pdf");
        assert_eq!(draft.text, None);
    }

    #[test]
    fn text_wins_over_the_bitmap_office_apps_attach() {
        let content = ClipboardContent {
            text: Some("A1\tB1".into()),
            html: Some("<table></table>".into()),
            image: Some(red_square()),
            ..ClipboardContent::default()
        };
        let draft = classify(content).expect("kept");
        assert_eq!(draft.kind, ClipKind::Text);
        assert_eq!(draft.image, None);
        assert_eq!(draft.html.as_deref(), Some("<table></table>"));
    }

    #[test]
    fn images_without_text_are_images() {
        let draft = classify(ClipboardContent {
            image: Some(red_square()),
            ..ClipboardContent::default()
        })
        .expect("kept");
        assert_eq!(draft.kind, ClipKind::Image);
        assert_eq!(draft.summary, "");
    }

    #[test]
    fn the_same_text_has_the_same_fingerprint_with_or_without_formatting() {
        let plain = classify(text("hello")).expect("kept");
        let formatted = classify(ClipboardContent {
            text: Some("hello".into()),
            html: Some("<b>hello</b>".into()),
            ..ClipboardContent::default()
        })
        .expect("kept");
        assert_eq!(plain.fingerprint, formatted.fingerprint);
    }

    #[test]
    fn different_content_has_different_fingerprints() {
        let hello = classify(text("hello")).expect("kept");
        let world = classify(text("world")).expect("kept");
        assert_ne!(hello.fingerprint, world.fingerprint);
    }

    #[test]
    fn excerpts_collapse_whitespace_onto_one_line() {
        assert_eq!(
            excerpt("  first\n\n  second\tthird  "),
            "first second third"
        );
    }

    #[test]
    fn excerpts_stop_at_the_summary_length() {
        let long = "word ".repeat(SUMMARY_MAX_CHARS);
        assert_eq!(excerpt(&long).chars().count(), SUMMARY_MAX_CHARS);
    }

    #[test]
    fn truncation_never_splits_a_character() {
        assert_eq!(truncate_chars("açaí", 3), "aça");
        assert_eq!(truncate_chars("açaí", 10), "açaí");
    }

    #[test]
    fn empty_formats_are_dropped() {
        let draft = classify(ClipboardContent {
            text: Some("hello".into()),
            html: Some("   ".into()),
            rtf: Some(Vec::new()),
            ..ClipboardContent::default()
        })
        .expect("kept");
        assert_eq!((draft.html, draft.rtf), (None, None));
    }
}
