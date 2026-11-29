//! Cutting the text of an image into strips of whole lines, each small
//! enough for a vision model to see at full size: a whole screenshot, shrunk
//! to fit, leaves small text unreadable.
//!
//! Lines side by side (say, two columns) form a row, and rows are never
//! split. Strips are cut halfway between rows, so no line shows in two
//! strips, nor half of one at an edge.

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
/// [`MAX_STRIP_PIXELS`] (a single larger row makes a strip by itself), each
/// encoded as a PNG.
pub(crate) fn cut(image: &RgbImage, lines: Vec<TextBox>) -> Result<Vec<Vec<u8>>> {
    layout(lines, image.width(), image.height())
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

/// Where the strips go in an image of this size.
fn layout(mut lines: Vec<TextBox>, width: u32, height: u32) -> Vec<TextBox> {
    lines.sort_by_key(|line| (line.top, line.left));
    let mut rows: Vec<TextBox> = Vec::new();
    for line in lines {
        match rows.last_mut() {
            Some(row) if line.top < row.bottom => *row = union(row, &line),
            _ => rows.push(line),
        }
    }
    let mut groups: Vec<TextBox> = Vec::new();
    for row in rows {
        match groups.last_mut() {
            Some(group)
                if pixels(&padded(&union(group, &row), width, height)) <= MAX_STRIP_PIXELS =>
            {
                *group = union(group, &row);
            }
            _ => groups.push(row),
        }
    }
    // Cut halfway between neighbouring groups, within the margin.
    let boundaries: Vec<u32> = groups
        .windows(2)
        .map(|pair| pair[0].bottom + (pair[1].top - pair[0].bottom) / 2)
        .collect();
    groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
            let padded = padded(group, width, height);
            let above = index
                .checked_sub(1)
                .map_or(0, |previous| boundaries[previous]);
            let below = boundaries.get(index).copied().unwrap_or(height);
            TextBox {
                top: padded.top.max(above),
                bottom: padded.bottom.min(below),
                ..padded
            }
        })
        .collect()
}

fn padded(area: &TextBox, width: u32, height: u32) -> TextBox {
    TextBox {
        left: area.left.saturating_sub(MARGIN),
        top: area.top.saturating_sub(MARGIN),
        right: (area.right + MARGIN).min(width),
        bottom: (area.bottom + MARGIN).min(height),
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

    #[test]
    fn lines_are_grouped_into_strips_within_the_limit() {
        let lines = (0..10).map(|index| line(10 + index * 22)).collect();

        let strips = layout(lines, 800, 400);

        // Four lines, 748 × 92 with their margins, fit; five would not.
        assert_eq!(strips.len(), 3);
        assert!(strips.iter().all(|strip| pixels(strip) <= MAX_STRIP_PIXELS));
    }

    #[test]
    fn strips_never_overlap_and_every_line_is_whole_in_one() {
        let lines: Vec<TextBox> = (0..10).map(|index| line(10 + index * 20)).collect();

        let strips = layout(lines.clone(), 800, 400);

        for pair in strips.windows(2) {
            assert!(pair[0].bottom <= pair[1].top, "{pair:?}");
        }
        for line in &lines {
            let holding = strips
                .iter()
                .filter(|strip| strip.top <= line.top && line.bottom <= strip.bottom)
                .count();
            assert_eq!(holding, 1, "{line:?}");
        }
    }

    #[test]
    fn lines_side_by_side_stay_in_the_same_strip() {
        let left = TextBox {
            left: 0,
            top: 100,
            right: 390,
            bottom: 118,
        };
        let right = TextBox {
            left: 410,
            top: 102,
            right: 800,
            bottom: 120,
        };

        let strips = layout(vec![right, left], 800, 400);

        assert_eq!(strips.len(), 1);
        assert_eq!((strips[0].left, strips[0].right), (0, 800));
    }

    #[test]
    fn a_row_past_the_limit_makes_a_strip_by_itself() {
        let long = TextBox {
            left: 0,
            top: 10,
            right: 3990,
            bottom: 40,
        };

        assert_eq!(layout(vec![long, line(60)], 4000, 100).len(), 2);
    }

    #[test]
    fn strips_are_encoded_as_pngs_of_their_size() {
        let image = RgbImage::new(800, 400);

        let strips = cut(&image, vec![line(10)]).expect("cut");

        let decoded = image::load_from_memory(&strips[0]).expect("a PNG");
        assert_eq!((decoded.width(), decoded.height()), (748, 26));
    }

    #[test]
    fn no_lines_make_no_strips() {
        assert_eq!(layout(Vec::new(), 10, 10).len(), 0);
    }
}
