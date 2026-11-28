//! Reading and writing the clipboard formats Magpie understands.

use std::io::Cursor;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::OnceLock;

use clipboard_win::formats::{self, CF_BITMAP, CF_HDROP, CF_UNICODETEXT};
use clipboard_win::options::NoClear;
use clipboard_win::{Clipboard, Getter, raw};
use image::{ImageFormat, Rgb, RgbImage, RgbaImage};
use magpie_core::{ClipboardContent, PngImage};

use crate::{Error, Result};

/// How many times opening the clipboard is retried while another
/// application holds it, 5 ms apart: up to a fifth of a second. Some
/// applications keep the clipboard open for a while right after they
/// announce a change, and giving up early would lose that copy.
const OPEN_ATTEMPTS: usize = 40;
/// The value a `CanIncludeInClipboardHistory` marker holds to opt out.
const EXCLUDED_FROM_HISTORY: u32 = 0;
/// The background transparent pixels are blended onto for the bitmap
/// format, which has no transparency.
const BITMAP_BACKGROUND: Rgb<u8> = Rgb([255, 255, 255]);
const OPAQUE: u16 = 255;

/// Formats identified by name, registered once per process.
#[derive(Debug)]
struct RegisteredFormats {
    html: Option<NonZeroU32>,
    rtf: Option<NonZeroU32>,
    png: Option<NonZeroU32>,
    /// Any data in this format asks monitors to ignore the whole copy.
    exclude_from_monitoring: Option<NonZeroU32>,
    /// Older convention with the same meaning, still used by some apps.
    viewer_ignore: Option<NonZeroU32>,
    /// A DWORD that is zero when the copy must stay out of any history.
    can_include_in_history: Option<NonZeroU32>,
}

impl RegisteredFormats {
    fn get() -> &'static Self {
        static FORMATS: OnceLock<RegisteredFormats> = OnceLock::new();
        FORMATS.get_or_init(|| Self {
            html: raw::register_format("HTML Format"),
            rtf: raw::register_format("Rich Text Format"),
            png: raw::register_format("PNG"),
            exclude_from_monitoring: raw::register_format(
                "ExcludeClipboardContentFromMonitorProcessing",
            ),
            viewer_ignore: raw::register_format("Clipboard Viewer Ignore"),
            can_include_in_history: raw::register_format("CanIncludeInClipboardHistory"),
        })
    }

    /// Whether the application that copied asked for the copy to stay private.
    fn marks_private(&self) -> bool {
        let flagged = [self.exclude_from_monitoring, self.viewer_ignore]
            .into_iter()
            .flatten()
            .any(|format| raw::is_format_avail(format.get()));
        flagged
            || self
                .can_include_in_history
                .and_then(read_bytes)
                .is_some_and(|bytes| dword(&bytes) == Some(EXCLUDED_FROM_HISTORY))
    }
}

/// The current clipboard content, or `None` when it is private or holds no
/// format Magpie understands. A format that fails to read is left out.
pub(super) fn read() -> Result<Option<ClipboardContent>> {
    let formats = RegisteredFormats::get();
    let _open = open()?;
    if formats.marks_private() {
        return Ok(None);
    }

    let content = ClipboardContent {
        text: read_text(),
        html: formats.html.and_then(read_html),
        rtf: formats.rtf.and_then(read_bytes),
        image: read_image(formats),
        files: read_files(),
    };
    let empty = content.text.is_none() && content.image.is_none() && content.files.is_empty();
    Ok((!empty).then_some(content))
}

/// Replaces the clipboard content with every format present in `content`.
pub(super) fn write(content: &ClipboardContent) -> Result<()> {
    let formats = RegisteredFormats::get();
    let bitmap = content.image.as_ref().map(bitmap_file).transpose()?;
    let _open = open()?;
    raw::empty().map_err(access)?;

    if let Some(text) = &content.text {
        raw::set_string_with(text, NoClear).map_err(access)?;
    }
    if let (Some(html), Some(format)) = (&content.html, formats.html) {
        raw::set_html(format.get(), html).map_err(access)?;
    }
    if let (Some(rtf), Some(format)) = (&content.rtf, formats.rtf) {
        raw::set_without_clear(format.get(), rtf).map_err(access)?;
    }
    if let Some(image) = &content.image {
        if let Some(format) = formats.png {
            raw::set_without_clear(format.get(), image.bytes()).map_err(access)?;
        }
        if let Some(bitmap) = &bitmap {
            raw::set_bitmap_with(bitmap, NoClear).map_err(access)?;
        }
    }
    if !content.files.is_empty() {
        let paths: Vec<String> = content
            .files
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        raw::set_file_list_with(&paths, NoClear).map_err(access)?;
    }
    Ok(())
}

fn open() -> Result<Clipboard> {
    Clipboard::new_attempts(OPEN_ATTEMPTS).map_err(access)
}

fn access(error: clipboard_win::ErrorCode) -> Error {
    Error::Access(error.to_string())
}

fn read_text() -> Option<String> {
    if !raw::is_format_avail(CF_UNICODETEXT) {
        return None;
    }
    let mut text = String::new();
    read_format(&formats::Unicode, &mut text, "text").then_some(text)
}

/// The HTML fragment that was copied, without the `CF_HTML` header.
fn read_html(format: NonZeroU32) -> Option<String> {
    if !raw::is_format_avail(format.get()) {
        return None;
    }
    let mut fragment = Vec::new();
    if let Err(error) = raw::get_html(format.get(), &mut fragment) {
        tracing::warn!(%error, "could not read HTML from the clipboard");
        return None;
    }
    String::from_utf8(fragment)
        .inspect_err(|error| tracing::warn!(%error, "ignored HTML that is not UTF-8"))
        .ok()
}

fn read_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    if raw::is_format_avail(CF_HDROP) && !read_format(&formats::FileList, &mut files, "file list") {
        files.clear();
    }
    files
}

/// The image, preferring the PNG that browsers and editors offer because it
/// keeps transparency, and falling back to the system bitmap.
fn read_image(formats: &RegisteredFormats) -> Option<PngImage> {
    if let Some(bytes) = formats.png.and_then(read_bytes) {
        match PngImage::from_png(bytes) {
            Ok(image) => return Some(image),
            Err(error) => tracing::warn!(%error, "ignored an unreadable PNG on the clipboard"),
        }
    }
    if !raw::is_format_avail(CF_BITMAP) {
        return None;
    }
    let mut bitmap = Vec::new();
    if !read_format(&formats::Bitmap, &mut bitmap, "bitmap") {
        return None;
    }
    PngImage::from_encoded(&bitmap)
        .inspect_err(|error| tracing::warn!(%error, "ignored an unreadable bitmap"))
        .ok()
}

fn read_bytes(format: NonZeroU32) -> Option<Vec<u8>> {
    if !raw::is_format_avail(format.get()) {
        return None;
    }
    let mut bytes = Vec::new();
    match raw::get_vec(format.get(), &mut bytes) {
        Ok(_) => Some(bytes),
        Err(error) => {
            tracing::warn!(%error, format = format.get(), "could not read a clipboard format");
            None
        }
    }
}

/// Reads one format into `out`, logging and returning `false` on failure.
fn read_format<T, F: Getter<T>>(format: &F, out: &mut T, name: &str) -> bool {
    match format.read_clipboard(out) {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, format = name, "could not read a clipboard format");
            false
        }
    }
}

/// A little-endian DWORD, as clipboard markers store their value.
fn dword(bytes: &[u8]) -> Option<u32> {
    let bytes: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

/// The image as a BMP file, for applications that only paste bitmaps.
fn bitmap_file(image: &PngImage) -> Result<Vec<u8>> {
    let opaque = flatten(&image.to_rgba()?, BITMAP_BACKGROUND);
    let mut file = Cursor::new(Vec::new());
    opaque
        .write_to(&mut file, ImageFormat::Bmp)
        .map_err(|error| Error::Image(error.into()))?;
    Ok(file.into_inner())
}

/// Blends every pixel onto `background`, removing transparency.
fn flatten(pixels: &RgbaImage, background: Rgb<u8>) -> RgbImage {
    RgbImage::from_fn(pixels.width(), pixels.height(), |x, y| {
        let [red, green, blue, alpha] = pixels.get_pixel(x, y).0;
        let blend = |channel: u8, base: u8| {
            let alpha = u16::from(alpha);
            let mixed = (u16::from(channel) * alpha + u16::from(base) * (OPAQUE - alpha)) / OPAQUE;
            u8::try_from(mixed).unwrap_or(u8::MAX)
        };
        Rgb([
            blend(red, background[0]),
            blend(green, background[1]),
            blend(blue, background[2]),
        ])
    })
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[test]
    fn dwords_are_little_endian() {
        assert_eq!(dword(&[1, 0, 0, 0]), Some(1));
        assert_eq!(dword(&[0, 0, 0, 0, 9]), Some(0));
        assert_eq!(dword(&[1, 0]), None);
    }

    #[test]
    fn flattening_blends_transparency_onto_the_background() {
        let pixels = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 0]));
        assert_eq!(
            flatten(&pixels, BITMAP_BACKGROUND).get_pixel(0, 0),
            &BITMAP_BACKGROUND
        );

        let opaque = RgbaImage::from_pixel(1, 1, Rgba([10, 20, 30, 255]));
        assert_eq!(
            flatten(&opaque, BITMAP_BACKGROUND).get_pixel(0, 0),
            &Rgb([10, 20, 30])
        );
    }

    #[test]
    fn bitmap_files_decode_back_to_the_same_size() {
        let image = PngImage::from_rgba(3, 2, [0, 128, 255, 255].repeat(6)).expect("valid");
        let bitmap = bitmap_file(&image).expect("encodes");
        let decoded = PngImage::from_encoded(&bitmap).expect("decodes");
        assert_eq!((decoded.width(), decoded.height()), (3, 2));
    }
}
