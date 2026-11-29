//! Reading the text in an image with PP-OCRv5: the detector finds lines,
//! the Latin recognizer reads each one, and the lines are put back in
//! reading order. Lines it cannot read are counted: they are most likely in
//! another script, for a model that reads any to transcribe, strip by strip.

mod detect;
mod layout;
mod recognize;
mod strips;

use std::fs;
use std::path::Path;

use image::RgbImage;
use ort::session::Session;
use ort::value::Tensor;

use detect::TextBox;

use crate::error::{Error, Result};
use crate::runtime::Runtime;

/// Both models take their image as this input.
const INPUT: &str = "x";
/// `PaddleOCR` appends a space to the dictionary as its last class.
const SPACE: &str = " ";
/// How many times wider than high a line the recognizer cannot read must be
/// to count as unread text. Measured on screenshots: icons it cannot read
/// are 0.8 to 1.7 times as wide as high, lines in other scripts 5 to 16.
const MIN_WORDS_ASPECT: u32 = 3;

/// What reading an image found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageText {
    /// The lines read, in reading order; empty when there are none.
    pub text: String,
    /// Lines of words found but not read: most likely in a script other
    /// than the Latin one.
    pub unread_lines: usize,
}

/// The OCR models, open and ready to read.
#[derive(Debug)]
pub struct ImageReader {
    detector: Session,
    recognizer: Session,
    /// The recognizer's characters; class `n` is `classes[n - 1]`.
    classes: Vec<String>,
}

impl ImageReader {
    /// Opens the detector, the recognizer and its dictionary.
    ///
    /// # Errors
    /// Fails when a model or the dictionary cannot be read.
    pub fn open(
        runtime: &Runtime,
        detector: &Path,
        recognizer: &Path,
        dictionary: &Path,
    ) -> Result<Self> {
        let mut classes: Vec<String> = fs::read_to_string(dictionary)?
            .lines()
            .map(str::to_owned)
            .collect();
        classes.push(SPACE.to_owned());
        Ok(Self {
            detector: runtime.session(detector)?,
            recognizer: runtime.session(recognizer)?,
            classes,
        })
    }

    /// The text in an encoded image (PNG or any format `image` reads), line
    /// by line, and how many lines it found but could not read.
    ///
    /// # Errors
    /// Fails when the image cannot be decoded or a model fails.
    pub fn read(&mut self, encoded: &[u8]) -> Result<ImageText> {
        let image = image::load_from_memory(encoded)?.to_rgb8();
        let boxes = self.detect(&image)?;
        let mut pieces = Vec::with_capacity(boxes.len());
        let mut unread_lines = 0;
        for text_box in boxes {
            let line = recognize::prepare(&image, text_box);
            let shape = [1, 3, recognize::LINE_HEIGHT as usize, line.width as usize];
            let input = Tensor::from_array((shape, line.tensor))?;
            let outputs = self.recognizer.run(ort::inputs![INPUT => input])?;
            let (shape, probabilities) = outputs[0].try_extract_tensor::<f32>()?;
            let class_count = shape
                .last()
                .and_then(|&count| usize::try_from(count).ok())
                .filter(|&count| count == self.classes.len() + 1)
                .ok_or_else(|| Error::Shape(format!("recognizer output {shape:?}")))?;
            match recognize::decode(probabilities, class_count, &self.classes) {
                Some(line) if line.confidence >= recognize::MIN_LINE_CONFIDENCE => {
                    pieces.push((text_box, line.text));
                }
                // Icons are about as wide as they are high; a line several
                // times wider holds words, in a script the recognizer lacks.
                _ if text_box.width() >= MIN_WORDS_ASPECT * text_box.height() => {
                    unread_lines += 1;
                }
                _ => {}
            }
        }
        Ok(ImageText {
            text: layout::reading_order(pieces),
            unread_lines,
        })
    }

    /// The text of an encoded image cut into strips of whole lines, top to
    /// bottom, each a PNG small enough for a vision model to read at full
    /// size; none when the image holds no text.
    ///
    /// # Errors
    /// Fails when the image cannot be decoded or encoded, or the detector
    /// fails.
    pub fn text_strips(&mut self, encoded: &[u8]) -> Result<Vec<Vec<u8>>> {
        let image = image::load_from_memory(encoded)?.to_rgb8();
        let boxes = self.detect(&image)?;
        strips::cut(&image, boxes)
    }

    /// The boxes around the lines of text in an image.
    fn detect(&mut self, image: &RgbImage) -> Result<Vec<TextBox>> {
        let mut prepared = detect::prepare(image);
        let shape = [1, 3, prepared.height as usize, prepared.width as usize];
        let input = Tensor::from_array((shape, std::mem::take(&mut prepared.tensor)))?;
        let outputs = self.detector.run(ort::inputs![INPUT => input])?;
        let (_, probabilities) = outputs[0].try_extract_tensor::<f32>()?;
        Ok(detect::boxes(probabilities, &prepared, image.dimensions()))
    }
}
