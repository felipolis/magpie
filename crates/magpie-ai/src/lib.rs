//! Magpie's local models, run on the CPU with ONNX Runtime: reading the
//! text in images (PP-OCRv5) and embedding texts and images for search by
//! meaning (`EmbeddingGemma` 2). The runtime library and the models are
//! downloaded by `magpie-models`; nothing here touches the network.

mod embed;
mod error;
mod ocr;
mod runtime;

pub use embed::{DIMENSIONS, EMBEDDING_MODEL, Embedder};
pub use error::{Error, Result};
pub use ocr::ImageReader;
pub use runtime::Runtime;
