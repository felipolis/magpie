/// Everything that can go wrong while running a model.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ONNX Runtime could not be loaded: {0}")]
    Load(String),

    #[error("the model failed: {0}")]
    Model(String),

    #[error("the image could not be read: {0}")]
    Image(#[from] image::ImageError),

    #[error("the text could not be tokenized: {0}")]
    Tokenizer(String),

    #[error("the dictionary could not be read: {0}")]
    Dictionary(#[from] std::io::Error),

    #[error("the model answered with an unexpected shape: {0}")]
    Shape(String),
}

/// Session builders carry themselves in their errors; only the message matters.
impl<T> From<ort::Error<T>> for Error
where
    ort::Error<T>: std::fmt::Display,
{
    fn from(error: ort::Error<T>) -> Self {
        Self::Model(error.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
