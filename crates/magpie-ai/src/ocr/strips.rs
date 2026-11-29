//! Cutting the text of an image into strips of whole lines, each small
//! enough for a vision model to see at full size: a whole screenshot, shrunk
//! to fit, leaves small text unreadable.

use image::codecs::png::PngEncoder;
use image::imageops;
use image::{ExtendedColorType, ImageEncoder as _, RgbImage};

use super::detect::TextBox;
use crate::error::Result;

/// The most pixels a strip may cover. Measured with Gemma 4 E4B: strips of
/// four lines of small text, 770 × 94 pixels, are read at full size within
/// the 280 image tokens the assistant allows each image.
const MAX_STRIP_PIXELS: u64 = 72_000;
/// Room left around the lines, so no character touches the edge.
const MARGIN: u32 = 4;

/// The lines of text, top to bottom, grouped into strips that stay within
/// [`MAX_STRIP_PIXELS`] (a single longer line makes a strip by itself), each
/// encoded as a PNG.
pub(crate) fn cut(image: &RgbImage, mut lines: Vec<TextBox>) -> Result<Vec<Vec<u8>>> {
    lines.sort_by_key(|line| (line.top, line.left));
    let (width, height) = image.dimensions();
    let mut strips: Vec<TextBox> = Vec::new();
    for line in lines {
        let line = padded(line, width, height);
        match strips.last_mut() {
            Some(strip) if pixels(&union(strip, &line)) <= MAX_STRIP_PIXELS => {
                *strip = union(strip, &line);
            }
            _ => strips.push(line),
        }
    }
    strips
        .iter()
        .map(|strip| {
            let crop =
                imageops::crop_imm(image, strip.left, strip.top, strip.width(), strip.height())
                    .to_image();
            let mut png = Vec::new();
            PngEncoder::new(&mut png).write_image(
                crop.as_raw(),
                crop.width(),
                crop.height(),
                ExtendedColorType::Rgb8,
            )?;
            Ok(png)
        })
        .collect()
}

fn padded(line: TextBox, width: u32, height: u32) -> TextBox {
    TextBox {
        left: line.left.saturating_sub(MARGIN),
        top: line.top.saturating_sub(MARGIN),
        right: (line.right + MARGIN).min(width),
        bottom: (line.bottom + MARGIN).min(height),
    }
}

fn union(first: &TextBox, second: &TextBox) -> TextBox {
    TextBox {
        left: first.left.min(second.left),
        top: first.top.min(second.top),
        right: first.right.max(second.right),
        bottom: first.bottom.max(second.bottom),
    }
}

fn pixels(area: &TextBox) -> u64 {
    u64::from(area.width()) * u64::from(area.height())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(top: u32) -> TextBox {
        TextBox {
            left: 20,
            top,
            right: 760,
            bottom: top + 18,
        }
    }

    fn sizes(strips: &[Vec<u8>]) -> Vec<(u32, u32)> {
        strips
            .iter()
            .map(|png| {
                let image = image::load_from_memory(png).expect("a PNG");
                (image.width(), image.height())
            })
            .collect()
    }

    #[test]
    fn lines_are_grouped_into_strips_within_the_limit() {
        let image = RgbImage::new(800, 400);
        let lines = (0..10).map(|index| line(10 + index * 22)).collect();

        let strips = cut(&image, lines).expect("cut");

        // Four lines of 748 pixels make 748 × 92 = 68,816 pixels; five would
        // pass the limit.
        assert_eq!(sizes(&strips), [(748, 92), (748, 92), (748, 48)]);
    }

    #[test]
    fn a_line_past_the_limit_makes_a_strip_by_itself() {
        let image = RgbImage::new(4000, 100);
        let long = TextBox {
            left: 0,
            top: 10,
            right: 3990,
            bottom: 40,
        };

        let strips = cut(&image, vec![long, line(60)]).expect("cut");

        assert_eq!(strips.len(), 2);
    }

    #[test]
    fn no_lines_make_no_strips() {
        assert_eq!(
            cut(&RgbImage::new(10, 10), Vec::new()).expect("cut").len(),
            0
        );
    }
}
