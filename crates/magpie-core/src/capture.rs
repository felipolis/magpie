use std::fmt;
use std::io::Cursor;
use std::path::PathBuf;

use image::error::{ParameterError, ParameterErrorKind};
use image::{ImageError, ImageFormat, RgbaImage};

use crate::error::{Error, Result};

/// One clipboard change, as reported by a platform adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub content: ClipboardContent,
    /// The application the copy came from, when the platform can tell.
    pub source: Option<SourceApp>,
}

/// The formats Magpie understands, read from the clipboard at one moment.
///
/// Applications usually offer several representations of the same copy (plain
/// text next to HTML, for example). Every one that was present is filled in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClipboardContent {
    pub text: Option<String>,
    pub html: Option<String>,
    /// Rich Text Format is a byte format: producers may emit code-page text.
    pub rtf: Option<Vec<u8>>,
    pub image: Option<PngImage>,
    pub files: Vec<PathBuf>,
}

impl ClipboardContent {
    /// Plain text only, as when the user asks to copy without formatting.
    #[must_use]
    pub fn plain_text(text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            ..Self::default()
        }
    }
}

/// The application that owned the clipboard when something was copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceApp {
    /// A stable key for the application: its executable path or bundle id.
    pub identity: String,
    /// The name people know the application by.
    pub name: String,
    pub icon: Option<PngImage>,
}

/// A bitmap kept as PNG, with the size and a digest of its pixels.
///
/// The digest identifies the picture itself, so the same image copied twice
/// is recognised even when two applications encode it differently.
#[derive(Clone, PartialEq, Eq)]
pub struct PngImage {
    width: u32,
    height: u32,
    bytes: Vec<u8>,
    pixel_digest: [u8; 32],
}

impl PngImage {
    /// Encodes 8-bit RGBA pixels, row by row from the top.
    ///
    /// # Errors
    /// Fails when the buffer length does not match the dimensions.
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self> {
        let pixels = RgbaImage::from_raw(width, height, rgba).ok_or_else(|| {
            Error::Image(ImageError::Parameter(ParameterError::from_kind(
                ParameterErrorKind::DimensionMismatch,
            )))
        })?;
        Ok(Self::with_pixels(encode_png(&pixels)?, &pixels))
    }

    /// Keeps PNG bytes as they are, after checking they decode.
    ///
    /// # Errors
    /// Fails when the bytes are not a valid PNG.
    pub fn from_png(bytes: Vec<u8>) -> Result<Self> {
        let pixels = image::load_from_memory_with_format(&bytes, ImageFormat::Png)?.into_rgba8();
        Ok(Self::with_pixels(bytes, &pixels))
    }

    /// Converts an image in any format Magpie reads (BMP, TIFF, PNG) to PNG.
    ///
    /// # Errors
    /// Fails when the bytes are not an image in a supported format.
    pub fn from_encoded(bytes: &[u8]) -> Result<Self> {
        let pixels = image::load_from_memory(bytes)?.into_rgba8();
        let (width, height) = pixels.dimensions();
        Self::from_rgba(width, height, pixels.into_raw())
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The decoded pixels, for platforms that need a bitmap on the clipboard.
    ///
    /// # Errors
    /// Fails only if the stored PNG became unreadable.
    pub fn to_rgba(&self) -> Result<RgbaImage> {
        Ok(image::load_from_memory_with_format(&self.bytes, ImageFormat::Png)?.into_rgba8())
    }

    pub(crate) const fn pixel_digest(&self) -> &[u8; 32] {
        &self.pixel_digest
    }

    fn with_pixels(bytes: Vec<u8>, pixels: &RgbaImage) -> Self {
        let (width, height) = pixels.dimensions();
        let mut hasher = blake3::Hasher::new();
        hasher.update(&width.to_le_bytes());
        hasher.update(&height.to_le_bytes());
        hasher.update(pixels.as_raw());
        Self {
            width,
            height,
            bytes,
            pixel_digest: *hasher.finalize().as_bytes(),
        }
    }
}

impl fmt::Debug for PngImage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PngImage")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("bytes", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

/// Re-encodes a decoded image as PNG bytes.
pub(crate) fn encode_png(pixels: &RgbaImage) -> Result<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    pixels.write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];

    fn red_pixels(width: u32, height: u32) -> Vec<u8> {
        RED.repeat(usize::try_from(width * height).expect("small image"))
    }

    #[test]
    fn from_rgba_rejects_a_buffer_of_the_wrong_size() {
        assert!(PngImage::from_rgba(2, 2, vec![0; 3]).is_err());
    }

    #[test]
    fn the_same_pixels_have_the_same_digest_whatever_the_encoding() {
        let encoded = PngImage::from_rgba(3, 2, red_pixels(3, 2)).expect("valid pixels");
        let mut bmp = Cursor::new(Vec::new());
        RgbaImage::from_raw(3, 2, red_pixels(3, 2))
            .expect("valid pixels")
            .write_to(&mut bmp, ImageFormat::Bmp)
            .expect("bmp encodes");
        let from_bmp = PngImage::from_encoded(bmp.get_ref()).expect("bmp decodes");

        assert_eq!(encoded.pixel_digest(), from_bmp.pixel_digest());
        assert_eq!((from_bmp.width(), from_bmp.height()), (3, 2));
    }

    #[test]
    fn from_png_keeps_the_original_bytes() {
        let encoded = PngImage::from_rgba(1, 1, red_pixels(1, 1)).expect("valid pixels");
        let reread = PngImage::from_png(encoded.bytes().to_vec()).expect("png decodes");
        assert_eq!(reread.bytes(), encoded.bytes());
    }

    #[test]
    fn from_png_rejects_other_data() {
        assert!(PngImage::from_png(b"not an image".to_vec()).is_err());
    }
}
