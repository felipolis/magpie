//! The clipboard formats Magpie reads and writes, by their Linux names.
//!
//! Wayland names formats with MIME types, and X11 with target atoms whose
//! names follow the same conventions, so both backends share this module.
//! The names are the ones GTK, Qt, Chromium and Firefox put on the clipboard.

use std::path::PathBuf;
use std::sync::Arc;

use magpie_core::{ClipboardContent, PngImage};
use url::Url;

/// Plain-text names, best first. `UTF8_STRING` is the X11 convention; bare
/// `text/plain` declares no charset and is read as UTF-8 as a last resort.
const TEXT: [&str; 3] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"];

const HTML: &str = "text/html";

/// Rich Text Format names, best first.
const RTF: [&str; 2] = ["text/rtf", "application/rtf"];

const PNG: &str = "image/png";

/// Image formats converted to PNG when no PNG is offered, best first.
const CONVERTIBLE_IMAGES: [&str; 3] = ["image/tiff", "image/bmp", "image/x-bmp"];

/// An RFC 2483 list of URIs, one per line.
const URI_LIST: &str = "text/uri-list";

/// GNOME Files pastes files only from this list: the word `copy` on the
/// first line, then one URI per line.
const GNOME_COPIED_FILES: &str = "x-special/gnome-copied-files";

/// The first line of a [`GNOME_COPIED_FILES`] list for a copy (not a cut).
const GNOME_COPY_ACTION: &str = "copy";

/// KDE's convention, also followed by `KeePassXC`, for marking a copy that a
/// clipboard manager should not keep.
const PASSWORD_MANAGER_HINT: &str = "x-kde-passwordManagerHint";

/// The [`PASSWORD_MANAGER_HINT`] value that asks not to record the copy.
const SECRET: &str = "secret";

/// Offered with everything Magpie writes, so the watcher recognises its own
/// writes. Its content is empty.
const MAGPIE_MARKER: &str = "application/x-magpie-clip";

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
const UTF16_LE_BOM: [u8; 2] = [0xFF, 0xFE];
const UTF16_BE_BOM: [u8; 2] = [0xFE, 0xFF];

/// One representation of content Magpie puts on the clipboard.
#[derive(Debug, Clone)]
pub(super) struct Format {
    pub(super) mime_type: &'static str,
    pub(super) bytes: Arc<[u8]>,
}

impl Format {
    fn new(mime_type: &'static str, bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            mime_type,
            bytes: bytes.into(),
        }
    }
}

/// Every representation of `content` Magpie offers, its marker included.
pub(super) fn formats_for(content: &ClipboardContent) -> Vec<Format> {
    let mut formats = vec![Format::new(MAGPIE_MARKER, Vec::new())];
    if let Some(text) = &content.text {
        let bytes: Arc<[u8]> = text.as_bytes().into();
        formats.extend(TEXT.map(|name| Format::new(name, Arc::clone(&bytes))));
    }
    if let Some(html) = &content.html {
        formats.push(Format::new(HTML, html.as_bytes()));
    }
    if let Some(rtf) = &content.rtf {
        let bytes: Arc<[u8]> = rtf.as_slice().into();
        formats.extend(RTF.map(|name| Format::new(name, Arc::clone(&bytes))));
    }
    if let Some(image) = &content.image {
        formats.push(Format::new(PNG, image.bytes()));
    }
    let uris = file_uris(&content.files);
    if !uris.is_empty() {
        formats.push(Format::new(URI_LIST, uris.join("\r\n").into_bytes()));
        let gnome_list = [GNOME_COPY_ACTION.to_owned()].into_iter().chain(uris);
        formats.push(Format::new(
            GNOME_COPIED_FILES,
            gnome_list.collect::<Vec<_>>().join("\n").into_bytes(),
        ));
    }
    formats
}

/// Reads the formats Magpie understands from content another application
/// put on the clipboard.
///
/// `offered` names the formats on the clipboard and `fetch` transfers one of
/// them, returning `None` when the transfer fails. Returns `None` when the
/// content must not be recorded: Magpie wrote it, a password manager marked
/// it secret, or nothing readable was offered.
pub(super) fn read_offer(
    offered: &[String],
    fetch: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Option<ClipboardContent> {
    let mut offer = Offer { offered, fetch };
    if offer.offers(MAGPIE_MARKER) {
        return None;
    }
    if offer.offers(PASSWORD_MANAGER_HINT) {
        // A hint that cannot be read is treated as secret: when in doubt,
        // keep a password out of the history.
        let hint = offer.read(&[PASSWORD_MANAGER_HINT]);
        if hint.is_none_or(|hint| decode_text(&hint).trim() == SECRET) {
            return None;
        }
    }

    let content = ClipboardContent {
        text: offer.read(&TEXT).map(|bytes| decode_text(&bytes)),
        html: offer.read(&[HTML]).map(|bytes| decode_text(&bytes)),
        rtf: offer.read(&RTF),
        image: read_image(&mut offer),
        files: offer
            .read(&[URI_LIST])
            .map(|bytes| parse_uri_list(&decode_text(&bytes)))
            .unwrap_or_default(),
    };
    (content != ClipboardContent::default()).then_some(content)
}

/// The formats on the clipboard and the means to transfer them.
struct Offer<'a, F> {
    offered: &'a [String],
    fetch: F,
}

impl<F: FnMut(&str) -> Option<Vec<u8>>> Offer<'_, F> {
    /// Whether `name` is offered. Names are compared ignoring ASCII case,
    /// as MIME types are case-insensitive.
    fn offers(&self, name: &str) -> bool {
        self.offered
            .iter()
            .any(|offered| offered.eq_ignore_ascii_case(name))
    }

    /// The bytes of the first of `names` (best first) that is offered and
    /// transfers.
    fn read(&mut self, names: &[&str]) -> Option<Vec<u8>> {
        let Self { offered, fetch } = self;
        names
            .iter()
            .filter_map(|name| {
                offered
                    .iter()
                    .find(|offered| offered.eq_ignore_ascii_case(name))
            })
            .find_map(|offered| fetch(offered))
    }
}

/// The image on the clipboard: PNG as it is, else another format converted.
fn read_image<F: FnMut(&str) -> Option<Vec<u8>>>(offer: &mut Offer<'_, F>) -> Option<PngImage> {
    if let Some(png) = offer.read(&[PNG]) {
        match PngImage::from_png(png) {
            Ok(image) => return Some(image),
            Err(error) => tracing::warn!(%error, "the clipboard PNG could not be read"),
        }
    }
    let encoded = offer.read(&CONVERTIBLE_IMAGES)?;
    PngImage::from_encoded(&encoded)
        .inspect_err(|error| tracing::warn!(%error, "the clipboard image could not be converted"))
        .ok()
}

/// Decodes clipboard text, which some producers write as UTF-16 with a byte
/// order mark (older Firefox does for HTML) or end with a C string
/// terminator. Anything else is read as UTF-8, replacing invalid sequences.
fn decode_text(bytes: &[u8]) -> String {
    let mut text = if let Some(rest) = bytes.strip_prefix(&UTF8_BOM) {
        String::from_utf8_lossy(rest).into_owned()
    } else if let Some(rest) = bytes.strip_prefix(&UTF16_LE_BOM) {
        decode_utf16(rest, u16::from_le_bytes)
    } else if let Some(rest) = bytes.strip_prefix(&UTF16_BE_BOM) {
        decode_utf16(rest, u16::from_be_bytes)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let terminated_length = text.trim_end_matches('\0').len();
    text.truncate(terminated_length);
    text
}

fn decode_utf16(bytes: &[u8], code_unit: fn([u8; 2]) -> u16) -> String {
    let (pairs, _odd_byte) = bytes.as_chunks::<2>();
    char::decode_utf16(pairs.iter().map(|&pair| code_unit(pair)))
        .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

/// The local paths in an RFC 2483 URI list. Comments and URIs that are not
/// local `file:` URIs are skipped.
fn parse_uri_list(list: &str) -> Vec<PathBuf> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| Url::parse(line).ok())
        .filter(|uri| uri.scheme() == "file")
        .filter_map(|uri| uri.to_file_path().ok())
        .collect()
}

/// `file:` URIs for `paths`. Relative paths have no URI and are skipped.
fn file_uris(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| {
            let uri = Url::from_file_path(path).inspect_err(|()| {
                tracing::warn!(path = %path.display(), "a relative path cannot be put on the clipboard");
            });
            uri.ok().map(String::from)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// Reads `formats` the way a backend would, as if another app offered them.
    fn read_formats(formats: &[Format]) -> Option<ClipboardContent> {
        let offered: Vec<String> = formats.iter().map(|f| f.mime_type.to_owned()).collect();
        let bytes: HashMap<&str, &[u8]> =
            formats.iter().map(|f| (f.mime_type, &*f.bytes)).collect();
        read_offer(&offered, |name| bytes.get(name).map(|b| b.to_vec()))
    }

    fn without_marker(formats: Vec<Format>) -> Vec<Format> {
        formats
            .into_iter()
            .filter(|f| f.mime_type != MAGPIE_MARKER)
            .collect()
    }

    #[test]
    fn every_written_format_reads_back() {
        let content = ClipboardContent {
            text: Some("hello".to_owned()),
            html: Some("<b>hello</b>".to_owned()),
            rtf: Some(b"{\\rtf1 hello}".to_vec()),
            image: Some(PngImage::from_rgba(1, 1, vec![255, 0, 0, 255]).expect("valid pixels")),
            files: vec![PathBuf::from("/tmp/a b.txt"), PathBuf::from("/home/ü.png")],
        };
        let read = read_formats(&without_marker(formats_for(&content)));
        assert_eq!(read, Some(content));
    }

    #[test]
    fn magpie_own_content_is_skipped() {
        let formats = formats_for(&ClipboardContent::plain_text("mine"));
        assert_eq!(read_formats(&formats), None);
    }

    #[test]
    fn secret_content_is_skipped() {
        let formats = [
            Format::new("text/plain", b"hunter2".as_slice()),
            Format::new(PASSWORD_MANAGER_HINT, b"secret".as_slice()),
        ];
        assert_eq!(read_formats(&formats), None);
    }

    #[test]
    fn an_unreadable_password_hint_counts_as_secret() {
        let offered = ["text/plain".to_owned(), PASSWORD_MANAGER_HINT.to_owned()];
        let read = read_offer(&offered, |name| {
            (name == "text/plain").then(|| b"x".to_vec())
        });
        assert_eq!(read, None);
    }

    #[test]
    fn other_password_hints_are_recorded() {
        let formats = [
            Format::new("text/plain", b"public".as_slice()),
            Format::new(PASSWORD_MANAGER_HINT, b"accepted".as_slice()),
        ];
        assert_eq!(
            read_formats(&formats),
            Some(ClipboardContent::plain_text("public"))
        );
    }

    #[test]
    fn utf8_text_is_preferred_and_names_ignore_case() {
        let formats = [
            Format::new("text/plain", b"fallback".as_slice()),
            Format::new("TEXT/PLAIN;CHARSET=UTF-8", "préféré".as_bytes()),
        ];
        assert_eq!(
            read_formats(&formats),
            Some(ClipboardContent::plain_text("préféré"))
        );
    }

    #[test]
    fn a_failed_transfer_falls_back_to_the_next_name() {
        let offered = ["UTF8_STRING".to_owned(), "text/plain".to_owned()];
        let read = read_offer(&offered, |name| {
            (name == "text/plain").then(|| b"ok".to_vec())
        });
        assert_eq!(read, Some(ClipboardContent::plain_text("ok")));
    }

    #[test]
    fn nothing_readable_is_no_content() {
        let formats = [Format::new("application/x-unknown", b"?".as_slice())];
        assert_eq!(read_formats(&formats), None);
    }

    #[test]
    fn text_decoding_handles_byte_order_marks_and_terminators() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFplain\0"), "plain");
        assert_eq!(decode_text(b"\xFF\xFEh\0i\0"), "hi");
        assert_eq!(decode_text(b"\xFE\xFF\0h\0i"), "hi");
        assert_eq!(decode_text(b"bad \xFF byte"), "bad \u{FFFD} byte");
    }

    #[test]
    fn uri_lists_keep_only_local_files() {
        let list = "# copied\r\nfile:///tmp/a%20b.txt\r\nhttps://example.com/x\r\n\r\nfile://localhost/etc/hosts\r\n";
        assert_eq!(
            parse_uri_list(list),
            [PathBuf::from("/tmp/a b.txt"), PathBuf::from("/etc/hosts")]
        );
    }

    #[test]
    fn files_are_offered_to_gnome_files_as_a_copy() {
        let content = ClipboardContent {
            files: vec![PathBuf::from("/tmp/one"), PathBuf::from("relative")],
            ..ClipboardContent::default()
        };
        let formats = formats_for(&content);
        let gnome = formats
            .iter()
            .find(|f| f.mime_type == GNOME_COPIED_FILES)
            .expect("GNOME list offered");
        assert_eq!(&*gnome.bytes, b"copy\nfile:///tmp/one");
    }
}
