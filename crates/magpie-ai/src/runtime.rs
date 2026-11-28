use std::path::Path;

use ort::environment::Environment;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;

use crate::error::{Error, Result};

/// Threads one model may use: enough to be quick, few enough that a
/// background app never makes the computer feel slow.
const MODEL_THREADS: usize = 2;

/// ONNX Runtime, loaded from the downloaded library. There is one per
/// process, for as long as the process runs.
#[derive(Debug)]
pub struct Runtime {
    environment: Environment,
}

impl Runtime {
    /// Loads the library at this absolute path. It must be the first use of
    /// ONNX Runtime in the process, so no other copy (Windows ships an older
    /// one in System32) is ever picked up.
    ///
    /// # Errors
    /// Fails when the library cannot be loaded or is older than 1.31.
    pub fn load(library: &Path) -> Result<Self> {
        let environment = ort::init_from(library)
            .map_err(|error| Error::Load(error.to_string()))?
            .with_name("magpie")
            // Microsoft's builds send telemetry unless told not to.
            .with_telemetry(false)
            .build()
            .map_err(|error| Error::Load(error.to_string()))?;
        Ok(Self { environment })
    }

    /// Opens a model, ready to run on the CPU.
    pub(crate) fn session(&self, model: &Path) -> Result<Session> {
        Ok(Session::builder(&self.environment)?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .with_intra_threads(MODEL_THREADS)?
            .with_inter_threads(1)?
            .with_intra_op_spinning(false)?
            .with_inter_op_spinning(false)?
            .commit_from_file(model)?)
    }
}
