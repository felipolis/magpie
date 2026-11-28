//! Turning an image into the vision encoder's input, as Gemma 4's image
//! processor does: scaled (keeping its shape) to at most 2520 patches of
//! 16 × 16 pixels, with sides that are multiples of 48, rescaled to [0, 1]
//! without normalization, and cut into patches in reading order.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel sizes and coordinates are non-negative and far below 2^23, so they round-trip through f32 exactly enough"
)]

use image::RgbImage;
use image::imageops::{self, FilterType};

const PATCH: u32 = 16;
/// Every 3 × 3 patches pool into one token; sides are multiples of 48.
const POOLING: u32 = 3;
const SIDE_MULTIPLE: u32 = PATCH * POOLING;
pub(crate) const MAX_TOKENS: u32 = 280;
pub(crate) const MAX_PATCHES: u32 = MAX_TOKENS * POOLING * POOLING;
/// Values in one patch: 16 × 16 pixels × 3 channels.
pub(crate) const PATCH_VALUES: usize = (PATCH * PATCH * 3) as usize;

/// The vision encoder's inputs, padded to [`MAX_PATCHES`] patches.
#[derive(Debug)]
pub(crate) struct Patches {
    /// `[MAX_PATCHES, 768]` pixel values, row by row, each patch in
    /// (row, column, channel) order.
    pub pixels: Vec<f32>,
    /// `[MAX_PATCHES, 2]` (column, row) of each patch; `-1` for padding.
    pub positions: Vec<i64>,
}

pub(crate) fn prepare(image: &RgbImage) -> Patches {
    let (width, height) = target_size(image.width(), image.height());
    let resized = imageops::resize(image, width, height, FilterType::CatmullRom);
    let (columns, rows) = (width / PATCH, height / PATCH);
    let mut pixels = vec![0.0; MAX_PATCHES as usize * PATCH_VALUES];
    let mut positions = vec![-1; MAX_PATCHES as usize * 2];
    for row in 0..rows {
        for column in 0..columns {
            let patch = (row * columns + column) as usize;
            let mut value = patch * PATCH_VALUES;
            for dy in 0..PATCH {
                for dx in 0..PATCH {
                    let pixel = resized.get_pixel(column * PATCH + dx, row * PATCH + dy);
                    for channel in pixel.0 {
                        pixels[value] = f32::from(channel) / 255.0;
                        value += 1;
                    }
                }
            }
            positions[patch * 2] = i64::from(column);
            positions[patch * 2 + 1] = i64::from(row);
        }
    }
    Patches { pixels, positions }
}

/// The largest size, in multiples of 48, that keeps the image's shape and
/// fits in [`MAX_PATCHES`] patches. Small images are enlarged.
fn target_size(width: u32, height: u32) -> (u32, u32) {
    let (width_f, height_f) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let budget = f64::from(MAX_PATCHES * PATCH * PATCH);
    let factor = (budget / (width_f * height_f)).sqrt();
    let multiple = f64::from(SIDE_MULTIPLE);
    let side = |length: f64| ((factor * length / multiple).floor() * multiple) as u32;
    let (mut target_width, mut target_height) = (side(width_f), side(height_f));
    // A very long, thin image: one row (or column) of tokens, as long as fits.
    let longest = (MAX_PATCHES / (POOLING * POOLING)) * SIDE_MULTIPLE;
    if target_height == 0 {
        target_height = SIDE_MULTIPLE;
        target_width = (((width_f / height_f).floor() as u32) * SIDE_MULTIPLE).min(longest);
    } else if target_width == 0 {
        target_width = SIDE_MULTIPLE;
        target_height = (((height_f / width_f).floor() as u32) * SIDE_MULTIPLE).min(longest);
    }
    (target_width, target_height)
}

/// How many tokens the encoder makes of an image of this size.
#[cfg(test)]
fn tokens(width: u32, height: u32) -> u32 {
    let (target_width, target_height) = target_size(width, height);
    ((target_width / PATCH) * (target_height / PATCH) / (POOLING * POOLING)).min(MAX_TOKENS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_keep_the_shape_within_the_budget() {
        let (width, height) = target_size(1920, 1080);
        assert_eq!((width % 48, height % 48), (0, 0));
        assert!((width / PATCH) * (height / PATCH) <= MAX_PATCHES);
        assert!((f64::from(width) / f64::from(height) - 16.0 / 9.0).abs() < 0.1);
    }

    #[test]
    fn small_images_are_enlarged() {
        let (width, height) = target_size(32, 32);
        assert_eq!((width, height), (768, 768));
        assert_eq!(tokens(32, 32), 256);
    }

    #[test]
    fn thin_images_get_one_row() {
        assert_eq!(target_size(10_000, 10), (13_440, 48));
    }

    #[test]
    fn patches_follow_reading_order_and_padding_is_marked() {
        let mut image = RgbImage::new(96, 48);
        image.put_pixel(16, 0, image::Rgb([255, 0, 0]));

        let patches = prepare(&image);

        // 96 × 48 fits 2520 patches when enlarged; check the first patches.
        assert_eq!(&patches.positions[..4], &[0, 0, 1, 0]);
        assert_eq!(*patches.positions.last().unwrap(), -1);
        let filled = patches
            .positions
            .iter()
            .filter(|&&value| value >= 0)
            .count()
            / 2;
        assert!(filled <= MAX_PATCHES as usize);
    }
}
