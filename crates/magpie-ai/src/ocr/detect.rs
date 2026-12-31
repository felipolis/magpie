//! Finding text in an image with PP-OCRv6's detector: preparing its input
//! and turning its probability map into boxes, as `PaddleOCR`'s DB
//! post-processing does, with upright boxes (clipboard images are almost
//! always screenshots, where text runs straight).

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel sizes and coordinates are non-negative and far below 2^23, so they round-trip through f32 exactly enough"
)]

use image::RgbImage;
use image::imageops::{self, FilterType};

/// The detector sees sides that are multiples of this.
const SIDE_MULTIPLE: u32 = 32;
/// Smaller images are enlarged until their shorter side is this long.
const MIN_SIDE: u32 = 64;
/// Larger images are reduced until their longer side is this long. `PaddleOCR`
/// allows 4000; this bounds the memory a huge screenshot takes.
const MAX_SIDE: u32 = 2560;
/// `ImageNet` statistics, applied to channels in BGR order as `PaddleOCR` does.
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];
/// A pixel is text when its probability is above this. This and the next two
/// are the values the model was published with.
const PIXEL_THRESHOLD: f32 = 0.2;
/// A box is kept when the mean probability inside it is at least this.
const BOX_THRESHOLD: f32 = 0.45;
/// How far a box grows around its core, relative to its area/perimeter.
const UNCLIP_RATIO: f32 = 1.4;
/// Boxes with a shorter side than this are noise, before and after growing.
const MIN_CORE_SIDE: u32 = 3;
const MIN_BOX_SIDE: f32 = 5.0;
/// More candidate regions than this are not examined.
const MAX_CANDIDATES: usize = 1000;

/// The detector's input: a CHW tensor and how the image was scaled to it.
#[derive(Debug)]
pub(crate) struct Prepared {
    pub tensor: Vec<f32>,
    pub width: u32,
    pub height: u32,
    /// Original size over input size, per axis.
    pub scale_x: f32,
    pub scale_y: f32,
}

/// A box around a piece of text, in pixels of the original image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TextBox {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl TextBox {
    pub(crate) fn width(&self) -> u32 {
        self.right - self.left
    }

    pub(crate) fn height(&self) -> u32 {
        self.bottom - self.top
    }
}

/// Scales the image within the detector's limits, to sides that are
/// multiples of 32, and normalizes it into a BGR CHW tensor.
pub(crate) fn prepare(image: &RgbImage) -> Prepared {
    let (width, height) = image.dimensions();
    let (input_width, input_height) = input_size(width, height);
    let resized = imageops::resize(image, input_width, input_height, FilterType::Triangle);
    let plane = (input_width * input_height) as usize;
    let mut tensor = vec![0.0; plane * 3];
    for (index, pixel) in resized.pixels().enumerate() {
        let [red, green, blue] = pixel.0;
        for (channel, value) in [blue, green, red].into_iter().enumerate() {
            tensor[channel * plane + index] =
                (f32::from(value) / 255.0 - MEAN[channel]) / STD[channel];
        }
    }
    Prepared {
        tensor,
        width: input_width,
        height: input_height,
        scale_x: width as f32 / input_width as f32,
        scale_y: height as f32 / input_height as f32,
    }
}

fn input_size(width: u32, height: u32) -> (u32, u32) {
    let shorter = width.min(height).max(1) as f32;
    let longer = width.max(height).max(1) as f32;
    let mut ratio = if shorter < MIN_SIDE as f32 {
        MIN_SIDE as f32 / shorter
    } else {
        1.0
    };
    if longer * ratio > MAX_SIDE as f32 {
        ratio = MAX_SIDE as f32 / longer;
    }
    let side = |length: u32| {
        let scaled = (length as f32 * ratio / SIDE_MULTIPLE as f32).round() as u32;
        scaled.max(1) * SIDE_MULTIPLE
    };
    (side(width), side(height))
}

/// Turns the detector's probability map (one value per input pixel) into
/// boxes in the original image.
pub(crate) fn boxes(
    probabilities: &[f32],
    prepared: &Prepared,
    original: (u32, u32),
) -> Vec<TextBox> {
    let (width, height) = (prepared.width as usize, prepared.height as usize);
    let text: Vec<bool> = probabilities
        .iter()
        .map(|&value| value > PIXEL_THRESHOLD)
        .collect();
    // Specks are dropped before counting candidates, so a noisy screenshot
    // cannot use up the limit before its last lines of text.
    regions(&text, width, height)
        .into_iter()
        .filter(|region| {
            let core_width = region.right - region.left + 1;
            let core_height = region.bottom - region.top + 1;
            core_width.min(core_height) >= MIN_CORE_SIDE as usize
        })
        .take(MAX_CANDIDATES)
        .filter_map(|region| {
            let score = mean_inside(probabilities, width, &region);
            if score < BOX_THRESHOLD {
                return None;
            }
            grow(&region, prepared, original)
        })
        .collect()
}

/// A connected area of text pixels, by its bounds in the input.
#[derive(Debug)]
struct Region {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

/// Labels the 8-connected areas of text pixels.
fn regions(text: &[bool], width: usize, height: usize) -> Vec<Region> {
    let mut seen = vec![false; text.len()];
    let mut found = Vec::new();
    let mut stack = Vec::new();
    for start in 0..text.len() {
        if !text[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut region = Region {
            left: start % width,
            top: start / width,
            right: start % width,
            bottom: start / width,
        };
        while let Some(index) = stack.pop() {
            let (x, y) = (index % width, index / width);
            region.left = region.left.min(x);
            region.right = region.right.max(x);
            region.top = region.top.min(y);
            region.bottom = region.bottom.max(y);
            for neighbour_y in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for neighbour_x in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    let neighbour = neighbour_y * width + neighbour_x;
                    if text[neighbour] && !seen[neighbour] {
                        seen[neighbour] = true;
                        stack.push(neighbour);
                    }
                }
            }
        }
        found.push(region);
    }
    found
}

fn mean_inside(probabilities: &[f32], width: usize, region: &Region) -> f32 {
    let mut sum = 0.0;
    for y in region.top..=region.bottom {
        let row = &probabilities[y * width + region.left..=y * width + region.right];
        sum += row.iter().sum::<f32>();
    }
    let count = (region.right - region.left + 1) * (region.bottom - region.top + 1);
    sum / count as f32
}

/// Grows the core of a text area by the unclip distance, as the detector
/// marks only the middle of each line, and maps it to the original image.
fn grow(region: &Region, prepared: &Prepared, (width, height): (u32, u32)) -> Option<TextBox> {
    let core_width = (region.right - region.left + 1) as f32;
    let core_height = (region.bottom - region.top + 1) as f32;
    let distance = core_width * core_height * UNCLIP_RATIO / (2.0 * (core_width + core_height));
    if (core_width + 2.0 * distance).min(core_height + 2.0 * distance) < MIN_BOX_SIDE {
        return None;
    }
    let to_x = |x: f32| (x * prepared.scale_x).clamp(0.0, width as f32) as u32;
    let to_y = |y: f32| (y * prepared.scale_y).clamp(0.0, height as f32) as u32;
    let text_box = TextBox {
        left: to_x(region.left as f32 - distance),
        top: to_y(region.top as f32 - distance),
        right: to_x(region.right as f32 + 1.0 + distance),
        bottom: to_y(region.bottom as f32 + 1.0 + distance),
    };
    (text_box.width() > 0 && text_box.height() > 0).then_some(text_box)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_are_multiples_of_32_within_limits() {
        assert_eq!(input_size(1920, 1080), (1920, 1088));
        assert_eq!(input_size(5120, 1440), (2560, 736));
        assert_eq!(input_size(40, 20), (128, 64));
    }

    #[test]
    fn channels_are_normalized_in_bgr_order() {
        let image = RgbImage::from_pixel(32, 32, image::Rgb([255, 0, 0]));
        let prepared = prepare(&image);
        let plane = (prepared.width * prepared.height) as usize;

        let blue = prepared.tensor[0];
        let red = prepared.tensor[2 * plane];

        assert!((blue - (0.0 - MEAN[0]) / STD[0]).abs() < 1e-5);
        assert!((red - (1.0 - MEAN[2]) / STD[2]).abs() < 1e-5);
    }

    fn map_with(
        width: usize,
        height: usize,
        area: (usize, usize, usize, usize),
        value: f32,
    ) -> Vec<f32> {
        let mut map = vec![0.0; width * height];
        let (left, top, right, bottom) = area;
        for y in top..=bottom {
            for x in left..=right {
                map[y * width + x] = value;
            }
        }
        map
    }

    fn prepared(width: u32, height: u32, scale: f32) -> Prepared {
        Prepared {
            tensor: Vec::new(),
            width,
            height,
            scale_x: scale,
            scale_y: scale,
        }
    }

    #[test]
    fn a_confident_area_becomes_a_grown_box_in_original_pixels() {
        let map = map_with(64, 64, (10, 20, 49, 27), 0.9);

        let found = boxes(&map, &prepared(64, 64, 2.0), (128, 128));

        assert_eq!(found.len(), 1);
        let text_box = found[0];
        // The 40 × 8 core grows by 40·8·1.4 / 96 = 4⅔ pixels on each side.
        assert_eq!(
            text_box,
            TextBox {
                left: 10,
                top: 30,
                right: 109,
                bottom: 65
            }
        );
    }

    #[test]
    fn faint_and_tiny_areas_are_dropped() {
        let faint = map_with(64, 64, (10, 20, 49, 27), 0.4);
        let tiny = map_with(64, 64, (10, 20, 11, 21), 0.9);

        assert_eq!(boxes(&faint, &prepared(64, 64, 1.0), (64, 64)), []);
        assert_eq!(boxes(&tiny, &prepared(64, 64, 1.0), (64, 64)), []);
    }
}
