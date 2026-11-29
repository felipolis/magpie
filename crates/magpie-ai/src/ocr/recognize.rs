//! Reading one line of text with PP-OCRv5's Latin recognizer: preparing the
//! cropped line and decoding its output with greedy CTC, as `PaddleOCR` does.

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel sizes and coordinates are non-negative and far below 2^23, so they round-trip through f32 exactly enough"
)]

use image::RgbImage;
use image::imageops::{self, FilterType};

use super::detect::TextBox;

/// The recognizer sees lines this many pixels high.
pub(crate) const LINE_HEIGHT: u32 = 48;
/// Lines are at least this wide, `PaddleOCR`'s 320 × 48 shape.
const MIN_LINE_WIDTH: u32 = 320;
/// Wider lines are squeezed to this width.
const MAX_LINE_WIDTH: u32 = 3200;
/// Lines whose characters are, on average, less likely than this are not
/// read: noise, or a script the Latin recognizer does not know.
pub(crate) const MIN_LINE_CONFIDENCE: f32 = 0.5;

/// The recognizer's input for one line: a BGR CHW tensor of `width` pixels.
#[derive(Debug)]
pub(crate) struct Prepared {
    pub tensor: Vec<f32>,
    pub width: u32,
}

/// Crops a line out of the image, scales it to the recognizer's height and
/// normalizes it to [-1, 1], padding short lines on the right.
pub(crate) fn prepare(image: &RgbImage, text_box: TextBox) -> Prepared {
    let crop = imageops::crop_imm(
        image,
        text_box.left,
        text_box.top,
        text_box.width(),
        text_box.height(),
    )
    .to_image();
    let scaled_width =
        (LINE_HEIGHT as f32 * crop.width() as f32 / crop.height() as f32).ceil() as u32;
    let scaled_width = scaled_width.clamp(1, MAX_LINE_WIDTH);
    let width = scaled_width.max(MIN_LINE_WIDTH);
    let resized = imageops::resize(&crop, scaled_width, LINE_HEIGHT, FilterType::Triangle);
    let plane = (width * LINE_HEIGHT) as usize;
    let mut tensor = vec![0.0; plane * 3];
    for (x, y, pixel) in resized.enumerate_pixels() {
        let [red, green, blue] = pixel.0;
        let index = (y * width + x) as usize;
        for (channel, value) in [blue, green, red].into_iter().enumerate() {
            tensor[channel * plane + index] = f32::from(value) / 127.5 - 1.0;
        }
    }
    Prepared { tensor, width }
}

/// A line as the recognizer read it.
#[derive(Debug, PartialEq)]
pub(crate) struct Recognized {
    pub text: String,
    /// How likely its characters are, on average.
    pub confidence: f32,
}

/// Greedy CTC decoding: the likeliest class at each step, repeats merged and
/// blanks (class 0) dropped. `classes` are the dictionary's characters, with
/// the space `PaddleOCR` appends after them. Returns `None` when no
/// character was recognized.
pub(crate) fn decode(
    probabilities: &[f32],
    class_count: usize,
    classes: &[String],
) -> Option<Recognized> {
    let mut text = String::new();
    let mut confidence = 0.0;
    let mut kept = 0;
    let mut previous = 0;
    for step in probabilities.chunks_exact(class_count) {
        let (class, probability) = step
            .iter()
            .copied()
            .enumerate()
            .max_by(|first, second| first.1.total_cmp(&second.1))
            .unwrap_or((0, 0.0));
        if class != 0
            && class != previous
            && let Some(character) = classes.get(class - 1)
        {
            text.push_str(character);
            confidence += probability;
            kept += 1;
        }
        previous = class;
    }
    let text = text.trim();
    (kept > 0 && !text.is_empty()).then(|| Recognized {
        text: text.to_owned(),
        confidence: confidence / kept as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes() -> Vec<String> {
        ["a", "b", "ç", " "].map(str::to_owned).to_vec()
    }

    /// One step per class index, each certain of it.
    fn steps(indices: &[usize]) -> Vec<f32> {
        let count = classes().len() + 1;
        indices
            .iter()
            .flat_map(|&index| (0..count).map(move |class| if class == index { 1.0 } else { 0.0 }))
            .collect()
    }

    #[test]
    fn repeats_merge_and_blanks_split_them() {
        let decoded = decode(&steps(&[1, 1, 0, 1, 2, 0, 4, 3]), 5, &classes());

        assert_eq!(
            decoded,
            Some(Recognized {
                text: "aab ç".to_owned(),
                confidence: 1.0,
            })
        );
    }

    #[test]
    fn an_unsure_line_says_how_unsure() {
        let mut probabilities = steps(&[1, 2]);
        for value in &mut probabilities {
            if *value > 0.5 {
                *value = 0.3;
            }
        }

        let decoded = decode(&probabilities, 5, &classes()).expect("characters were recognized");

        assert!(decoded.confidence < MIN_LINE_CONFIDENCE);
    }

    #[test]
    fn only_blanks_recognize_nothing() {
        assert_eq!(decode(&steps(&[0, 0, 0]), 5, &classes()), None);
    }

    #[test]
    fn a_line_is_scaled_to_the_recognizer_height_and_padded() {
        let image = RgbImage::from_pixel(200, 100, image::Rgb([255, 255, 255]));
        let text_box = TextBox {
            left: 0,
            top: 0,
            right: 100,
            bottom: 24,
        };

        let prepared = prepare(&image, text_box);

        // 100 × 24 becomes 200 × 48, padded to the 320 minimum.
        assert_eq!(prepared.width, MIN_LINE_WIDTH);
        assert_eq!(prepared.tensor[0], 1.0);
        assert_eq!(prepared.tensor[(MIN_LINE_WIDTH - 1) as usize], 0.0);
    }
}
