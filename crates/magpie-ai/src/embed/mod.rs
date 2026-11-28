//! Vectors for search by meaning, made with `EmbeddingGemma` 2. Texts and
//! images land in one space, so a written query finds both. Vectors are cut
//! to 256 dimensions (the model is trained for it, at almost no loss) and
//! made unit length again, so comparing two is a dot product.

mod patches;

use std::path::Path;

use ort::session::Session;
use ort::value::Tensor;
use tokenizers::Tokenizer;

use crate::error::{Error, Result};
use crate::runtime::Runtime;

/// Names the vectors this module makes; vectors of another name differ.
pub const EMBEDDING_MODEL: &str = "embeddinggemma-2-q8-256";
/// Dimensions kept of each vector.
pub const DIMENSIONS: usize = 256;

/// Prefixes the model was trained with for retrieval.
const QUERY_PREFIX: &str = "task: search result | query: ";
const DOCUMENT_PREFIX: &str = "title: none | text: ";
/// Longer texts are cut before tokenizing: a clip's gist is in its start,
/// and this keeps embedding a huge copy quick.
const MAX_TEXT_CHARS: usize = 4_000;
const MAX_TOKENS: usize = 512;

/// Special tokens, as `tokenizer.json` numbers them.
const BEGIN: i64 = 2;
const END: i64 = 1;
const IMAGE_START: i64 = 255_999;
const IMAGE_TOKEN: i64 = 258_880;
const IMAGE_END: i64 = 258_882;
/// Width of the features the vision encoder hands the text model.
const FEATURE_WIDTH: usize = 512;
const MODEL_WIDTH: usize = 768;

/// The embedding models, open and ready.
#[derive(Debug)]
pub struct Embedder {
    text: Session,
    vision: Session,
    tokenizer: Tokenizer,
}

impl Embedder {
    /// Opens the text model, the vision encoder and the tokenizer. Each
    /// model's weights must sit beside it, under the name it expects.
    ///
    /// # Errors
    /// Fails when a model or the tokenizer cannot be read.
    pub fn open(
        runtime: &Runtime,
        text_model: &Path,
        vision_model: &Path,
        tokenizer: &Path,
    ) -> Result<Self> {
        Ok(Self {
            text: runtime.session(text_model)?,
            vision: runtime.session(vision_model)?,
            tokenizer: Tokenizer::from_file(tokenizer)
                .map_err(|error| Error::Tokenizer(error.to_string()))?,
        })
    }

    /// The vector of something the user is searching for.
    ///
    /// # Errors
    /// Fails when tokenizing or the model fails.
    pub fn query(&mut self, text: &str) -> Result<Vec<f32>> {
        self.text_vector(QUERY_PREFIX, text)
    }

    /// The vector of a clip's text.
    ///
    /// # Errors
    /// Fails when tokenizing or the model fails.
    pub fn document(&mut self, text: &str) -> Result<Vec<f32>> {
        self.text_vector(DOCUMENT_PREFIX, text)
    }

    /// The vector of an encoded image (PNG or any format `image` reads).
    ///
    /// # Errors
    /// Fails when the image cannot be decoded or a model fails.
    pub fn image(&mut self, encoded: &[u8]) -> Result<Vec<f32>> {
        let image = image::load_from_memory(encoded)?.to_rgb8();
        let patches = patches::prepare(&image);
        let count = patches::MAX_PATCHES as usize;
        let pixels = Tensor::from_array(([1, count, patches::PATCH_VALUES], patches.pixels))?;
        let positions = Tensor::from_array(([1, count, 2], patches.positions))?;
        let outputs = self.vision.run(ort::inputs![
            "pixel_values" => pixels,
            "pixel_position_ids" => positions,
        ])?;
        let (shape, features) = outputs[0].try_extract_tensor::<f32>()?;
        let tokens = match **shape {
            [tokens, width] if usize::try_from(width).ok() == Some(FEATURE_WIDTH) => {
                usize::try_from(tokens).map_err(|_| Error::Shape(format!("{shape:?}")))?
            }
            _ => return Err(Error::Shape(format!("vision output {shape:?}"))),
        };
        let features = features.to_vec();
        drop(outputs);

        let mut ids = Vec::with_capacity(tokens + 4);
        ids.extend([BEGIN, IMAGE_START]);
        ids.extend(std::iter::repeat_n(IMAGE_TOKEN, tokens));
        ids.extend([IMAGE_END, END]);
        self.embed(ids, (features, tokens))
    }

    fn text_vector(&mut self, prefix: &str, text: &str) -> Result<Vec<f32>> {
        let text: String = text.chars().take(MAX_TEXT_CHARS).collect();
        let encoding = self
            .tokenizer
            .encode(format!("{prefix}{text}"), true)
            .map_err(|error| Error::Tokenizer(error.to_string()))?;
        let mut ids: Vec<i64> = encoding.get_ids().iter().map(|&id| i64::from(id)).collect();
        if ids.len() > MAX_TOKENS {
            ids.truncate(MAX_TOKENS - 1);
            ids.push(END);
        }
        self.embed(ids, (Vec::new(), 0))
    }

    /// Runs the text model on token ids and, for images, the encoder's
    /// features; video and audio stay empty.
    fn embed(&mut self, ids: Vec<i64>, (features, tokens): (Vec<f32>, usize)) -> Result<Vec<f32>> {
        let length = ids.len();
        let input_ids = Tensor::from_array(([1, length], ids))?;
        let attention_mask = Tensor::from_array(([1, length], vec![1_i64; length]))?;
        let image_features = Tensor::from_array(([tokens, FEATURE_WIDTH], features))?;
        let video_features = Tensor::from_array(([0, FEATURE_WIDTH], Vec::<f32>::new()))?;
        let audio_features = Tensor::from_array(([0, FEATURE_WIDTH], Vec::<f32>::new()))?;
        let outputs = self.text.run(ort::inputs![
            "input_ids" => input_ids,
            "attention_mask" => attention_mask,
            "image_features" => image_features,
            "video_features" => video_features,
            "audio_features" => audio_features,
        ])?;
        let (shape, embedding) = outputs["sentence_embedding"].try_extract_tensor::<f32>()?;
        if embedding.len() != MODEL_WIDTH {
            return Err(Error::Shape(format!("embedding {shape:?}")));
        }
        Ok(shortened(embedding))
    }
}

/// The first [`DIMENSIONS`] values, made unit length again.
fn shortened(embedding: &[f32]) -> Vec<f32> {
    let kept = &embedding[..DIMENSIONS.min(embedding.len())];
    let length = kept.iter().map(|value| value * value).sum::<f32>().sqrt();
    if length <= f32::EPSILON {
        return kept.to_vec();
    }
    kept.iter().map(|value| value / length).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortened_vectors_are_unit_length() {
        let embedding: Vec<f32> = std::iter::successors(Some(1.0_f32), |value| Some(value + 1.0))
            .take(MODEL_WIDTH)
            .collect();

        let vector = shortened(&embedding);

        assert_eq!(vector.len(), DIMENSIONS);
        let length: f32 = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
        assert!((length - 1.0).abs() < 1e-5);
    }
}
