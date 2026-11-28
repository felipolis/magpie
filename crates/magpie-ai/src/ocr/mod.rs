//! Reading the text in an image with PP-OCRv5: the detector finds lines,
//! the Latin recognizer reads each one, and the lines are put back in
//! reading order.

mod detect;
mod layout;
mod recognize;

use std::fs;
use std::path::Path;

use ort::session::Session;
use ort::value::Tensor;

use crate::error::{Error, Result};
use crate::runtime::Runtime;

/// Both models take their image as this input.
const INPUT: &str = "x";
/// `PaddleOCR` appends a space to the dictionary as its last class.
const SPACE: &str = " ";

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
    /// by line; empty when there is none.
    ///
    /// # Errors
    /// Fails when the image cannot be decoded or a model fails.
    pub fn read(&mut self, encoded: &[u8]) -> Result<String> {
        let image = image::load_from_memory(encoded)?.to_rgb8();
        let mut prepared = detect::prepare(&image);
        let shape = [1, 3, prepared.height as usize, prepared.width as usize];
        let input = Tensor::from_array((shape, std::mem::take(&mut prepared.tensor)))?;
        let outputs = self.detector.run(ort::inputs![INPUT => input])?;
        let (_, probabilities) = outputs[0].try_extract_tensor::<f32>()?;
        let boxes = detect::boxes(probabilities, &prepared, image.dimensions());
        drop(outputs);

        let mut pieces = Vec::with_capacity(boxes.len());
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
            if let Some(text) = recognize::decode(probabilities, class_count, &self.classes) {
                pieces.push((text_box, text));
            }
        }
        Ok(layout::reading_order(pieces))
    }
}
