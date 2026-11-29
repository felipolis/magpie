//! Magpie's local models, run on the CPU with ONNX Runtime: reading the
//! text in images (PP-OCRv5) and embedding texts and images for search by
//! meaning (`EmbeddingGemma` 2) — and the assistant, Gemma 4 served by
//! llama.cpp, which rewrites texts and describes images. Runtimes and models
//! are downloaded by `magpie-models`; nothing here touches the network
//! beyond the assistant on localhost.

mod assistant;
mod embed;
mod error;
mod ocr;
mod pixels;
mod runtime;

pub use assistant::{Assistant, MAX_TEXT_CHARS};
pub use embed::{DIMENSIONS, EMBEDDING_MODEL, Embedder};
pub use error::{Error, Result};
pub use ocr::{ImageReader, ImageText};
pub use runtime::Runtime;
