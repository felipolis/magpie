use image::imageops;

use crate::capture::{PngImage, encode_png};
use crate::error::Result;

/// Longest edge of a list thumbnail, in pixels. Twice the size it is shown
/// at, so it stays sharp on high-density displays.
const THUMBNAIL_MAX_EDGE: u32 = 256;

/// A smaller copy of the image for lists, or `None` when the image is
/// already small enough to be shown as it is.
pub(crate) fn thumbnail(image: &PngImage) -> Result<Option<Vec<u8>>> {
    let (width, height) = (image.width(), image.height());
    if width.max(height) <= THUMBNAIL_MAX_EDGE {
        return Ok(None);
    }
    let (thumb_width, thumb_height) = fit_within(width, height, THUMBNAIL_MAX_EDGE);
    let scaled = imageops::thumbnail(&image.to_rgba()?, thumb_width, thumb_height);
    Ok(Some(encode_png(&scaled)?))
}

/// Scales dimensions down so the longest edge equals `max_edge`, keeping the
/// aspect ratio and never collapsing an edge to zero.
fn fit_within(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let longest = u64::from(width.max(height));
    let scale = |edge: u32| {
        let scaled = u64::from(edge) * u64::from(max_edge) / longest;
        u32::try_from(scaled).unwrap_or(max_edge).max(1)
    };
    (scale(width), scale(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(width: u32, height: u32) -> PngImage {
        let pixels = usize::try_from(width * height).expect("small image");
        PngImage::from_rgba(width, height, vec![0; pixels * 4]).expect("valid pixels")
    }

    #[test]
    fn small_images_need_no_thumbnail() {
        assert_eq!(thumbnail(&blank(THUMBNAIL_MAX_EDGE, 10)).expect("ok"), None);
    }

    #[test]
    fn large_images_are_scaled_to_the_maximum_edge() {
        let bytes = thumbnail(&blank(1_024, 512))
            .expect("ok")
            .expect("thumbnail made");
        let scaled = PngImage::from_png(bytes).expect("valid png");
        assert_eq!((scaled.width(), scaled.height()), (THUMBNAIL_MAX_EDGE, 128));
    }

    #[test]
    fn very_thin_images_keep_at_least_one_pixel() {
        assert_eq!(
            fit_within(10_000, 1, THUMBNAIL_MAX_EDGE),
            (THUMBNAIL_MAX_EDGE, 1)
        );
    }
}
