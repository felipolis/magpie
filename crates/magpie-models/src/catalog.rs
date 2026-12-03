//! Every file Magpie may download, pinned to one revision and checksum.
//!
//! - ONNX Runtime 1.31.1 comes from Microsoft's official `onnxruntime`
//!   package on `PyPI` (a wheel is a zip; only the library is kept). There is
//!   no build for Intel Macs, so the features are unavailable there.
//! - PP-OCRv5 (mobile detector and Latin recognizer) comes from
//!   `PaddlePaddle`'s official ONNX exports, Apache 2.0. The Latin model reads
//!   English, Portuguese, Spanish and about thirty other languages.
//! - `EmbeddingGemma` 2 comes from onnx-community's ONNX export, Apache 2.0:
//!   text in over a hundred languages and images, in one vector space.
//! - The assistant runs Gemma 4 (E4B, or E2B to save memory) from
//!   ggml-org's GGUF files, Apache 2.0, with llama.cpp's `llama-server`
//!   from its official release b12774 (v1.1.0).

use crate::asset::{Asset, Packing};

/// What the user can turn on, each with the files it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// Reading the text in copied images, so searching finds them.
    ImageText,
    /// Searching texts and images by what they mean.
    Meaning,
    /// The assistant that rewrites texts and describes images, with Gemma 4
    /// E4B.
    Assistant,
    /// The same assistant with Gemma 4 E2B, for computers with less memory.
    AssistantLight,
}

impl Feature {
    /// Every file the feature needs, the runtime included; `None` where no
    /// runtime exists for this computer.
    #[must_use]
    pub fn assets(self) -> Option<Vec<Asset>> {
        let (runtime, models): (Asset, &[Asset]) = match self {
            Self::ImageText => (RUNTIME?, &IMAGE_TEXT),
            Self::Meaning => (RUNTIME?, &MEANING),
            Self::Assistant => (LLAMA_SERVER?, &ASSISTANT),
            Self::AssistantLight => (LLAMA_SERVER?, &ASSISTANT_LIGHT),
        };
        Some([&[runtime], models].concat())
    }
}

/// The ONNX Runtime library, where it is available.
pub const RUNTIME: Option<Asset> = runtime();

const fn runtime() -> Option<Asset> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some(Asset {
            path: "runtime/1.31.1/onnxruntime.dll",
            url: "https://files.pythonhosted.org/packages/45/b2/793b4051d8dc6acb379ead9b72050f0ffa283ca49a6904add2e218b83e2e/onnxruntime-1.31.1-cp312-cp312-win_amd64.whl",
            sha256: "ae8a9a351efda685cc59a66226cdefaa37a126c1d66872ca23a2de9425326130",
            size: 14_888_466,
            packing: Packing::Zip {
                member: "onnxruntime/capi/onnxruntime.dll",
            },
        })
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some(Asset {
            path: "runtime/1.31.1/libonnxruntime.dylib",
            url: "https://files.pythonhosted.org/packages/0e/f7/cecc0efeeea83bff2f7789ae1b80f27fa0f0210d6d9d66d1f0031a6b5e47/onnxruntime-1.31.1-cp312-cp312-macosx_14_0_arm64.whl",
            sha256: "96dd2564b10ea7153ad9c207e7cd8e5917cb3ba521e0e0a62ac03486fdc8d56c",
            size: 20_882_125,
            packing: Packing::Zip {
                member: "onnxruntime/capi/libonnxruntime.1.31.1.dylib",
            },
        })
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(Asset {
            path: "runtime/1.31.1/libonnxruntime.so",
            url: "https://files.pythonhosted.org/packages/eb/27/c6a823bac55b2977bea2027c3ec9393a2c1002cb9a09eb40354563e02730/onnxruntime-1.31.1-cp312-cp312-manylinux_2_28_x86_64.whl",
            sha256: "1f3dea47f2f0e5117c2404cea7d21fd253ae7836a3bf167a501cdfbb2600d536",
            size: 23_760_988,
            packing: Packing::Zip {
                member: "onnxruntime/capi/libonnxruntime.so.1.31.1",
            },
        })
    } else {
        None
    }
}

/// PP-OCRv5 mobile text detector.
pub const TEXT_DETECTOR: Asset = Asset {
    path: "pp-ocrv5/mobile-det.onnx",
    url: "https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det_onnx/resolve/e6f4fa85f00e168c862bc462aebca69eef9b3d3d/inference.onnx",
    sha256: "a431985659dc921974177a95adcfbb90fd9e51989a5e04d70d0b75f597b6e61d",
    size: 4_826_518,
    packing: Packing::Plain,
};

/// PP-OCRv5 mobile recognizer for Latin scripts.
pub const TEXT_RECOGNIZER: Asset = Asset {
    path: "pp-ocrv5/latin-rec.onnx",
    url: "https://huggingface.co/PaddlePaddle/latin_PP-OCRv5_mobile_rec_onnx/resolve/89d3a50e2c27e2e7cceeab0e944c25c807d5db4f/inference.onnx",
    sha256: "7888113072263cb471b93f66dd5e2ad70548dc526fa1ace760d0d973dd121498",
    size: 8_042_023,
    packing: Packing::Plain,
};

/// The recognizer's characters, one per line.
pub const TEXT_DICTIONARY: Asset = Asset {
    path: "pp-ocrv5/latin-dict.txt",
    url: "https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/dab3fe35379033fdcb2d0e9572fac0b36c9a9ebf/ppocr/utils/dict/ppocrv5_latin_dict.txt",
    sha256: "ccbcc45730b3fbbd9050c5bc74db6a99067141ef1035e3d14889a84a6b9b1aff",
    size: 2_616,
    packing: Packing::Plain,
};

const IMAGE_TEXT: [Asset; 3] = [TEXT_DETECTOR, TEXT_RECOGNIZER, TEXT_DICTIONARY];

/// A file of the onnx-community export, at the pinned revision.
macro_rules! embedding_file {
    ($path:literal) => {
        concat!(
            "https://huggingface.co/onnx-community/embeddinggemma-2-ONNX/resolve/daa72c51243991dfcaf9f9137d2c573d8f7790c0/",
            $path
        )
    };
}

/// `EmbeddingGemma` 2's text model graph (8-bit); its weights sit beside it.
pub const TEXT_ENCODER: Asset = Asset {
    path: "embeddinggemma-2/model_quantized.onnx",
    url: embedding_file!("onnx/model_quantized.onnx"),
    sha256: "d06edd601f851c633a2519304cbeb8dc6170d7ceb61b436625c17fb9b6e74953",
    size: 495_165,
    packing: Packing::Plain,
};

/// The text model's weights, read from the graph's folder by this name.
pub const TEXT_ENCODER_WEIGHTS: Asset = Asset {
    path: "embeddinggemma-2/model_quantized.onnx_data",
    url: embedding_file!("onnx/model_quantized.onnx_data"),
    sha256: "278a7ff1248c3618e4bd11a607fc54f7bdc7778854230f3956d3f86bd9db4f3b",
    size: 313_724_928,
    packing: Packing::Plain,
};

/// `EmbeddingGemma` 2's vision encoder graph (4-bit); its weights sit beside it.
pub const IMAGE_ENCODER: Asset = Asset {
    path: "embeddinggemma-2/vision_encoder_q4.onnx",
    url: embedding_file!("onnx/vision_encoder_q4.onnx"),
    sha256: "7ea284226d4938f0ad921ab091f1d80a9ca699aa802984ef5cd5eec4f4761d96",
    size: 159_400,
    packing: Packing::Plain,
};

pub const IMAGE_ENCODER_WEIGHTS: Asset = Asset {
    path: "embeddinggemma-2/vision_encoder_q4.onnx_data",
    url: embedding_file!("onnx/vision_encoder_q4.onnx_data"),
    sha256: "0a9d6c927334f152a33dd90874f65d6ea5228999abe6a450d3f7813677fa704c",
    size: 108_957_696,
    packing: Packing::Plain,
};

pub const TOKENIZER: Asset = Asset {
    path: "embeddinggemma-2/tokenizer.json",
    url: embedding_file!("tokenizer.json"),
    sha256: "4d777ef5bdc1aa36227abdfb77c3e49e7b9c892d16e1b6bda41c393504828be4",
    size: 32_170_510,
    packing: Packing::Plain,
};

const MEANING: [Asset; 5] = [
    TEXT_ENCODER,
    TEXT_ENCODER_WEIGHTS,
    IMAGE_ENCODER,
    IMAGE_ENCODER_WEIGHTS,
    TOKENIZER,
];

/// llama.cpp's server with its libraries, where a build exists. On Windows
/// and Linux it is the Vulkan build: it runs the assistant on the graphics
/// card (dedicated first, integrated otherwise) and on the processor where
/// there is none, since it loads its Vulkan part only when it can. The
/// macOS build uses the Apple graphics through Metal.
pub const LLAMA_SERVER: Option<Asset> = llama_server();

/// Files of earlier versions, deleted when found: the processor-only
/// llama.cpp that the Vulkan build replaced.
pub const RETIRED: &[&str] = if cfg!(any(target_os = "windows", target_os = "linux")) {
    &["llama.cpp/b12774"]
} else {
    &[]
};

/// A file of llama.cpp's release b12774.
macro_rules! llama_release {
    ($file:literal) => {
        concat!(
            "https://github.com/ggml-org/llama.cpp/releases/download/b12774/",
            $file
        )
    };
}

const fn llama_server() -> Option<Asset> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some(Asset {
            path: "llama.cpp/b12774-vulkan/llama-server.exe",
            url: llama_release!("llama-b12774-bin-win-vulkan-x64.zip"),
            sha256: "d29a16265d26ef7598209caaf1a544cbfa6abe2858c24b0ce4ae6bff87a76f22",
            size: 39_160_850,
            packing: Packing::ZipFolder,
        })
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some(Asset {
            path: "llama.cpp/b12774/llama-server",
            url: llama_release!("llama-b12774-bin-macos-arm64.tar.gz"),
            sha256: "70311c4751ed3221e63f47769327dd088d7400f76dcfb81c66ec843db165814d",
            size: 16_889_601,
            packing: Packing::TarGzFolder {
                root: "llama-b12774",
            },
        })
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(Asset {
            path: "llama.cpp/b12774-vulkan/llama-server",
            url: llama_release!("llama-b12774-bin-ubuntu-vulkan-x64.tar.gz"),
            sha256: "75b7044df1232bd5bc78ffc753f14a5a44d9f3b5c67228b6103705c57084d02d",
            size: 37_166_104,
            packing: Packing::TarGzFolder {
                root: "llama-b12774",
            },
        })
    } else {
        None
    }
}

/// Gemma 4 E4B, 4-bit, and its vision projector.
pub const ASSISTANT_MODEL: Asset = Asset {
    path: "gemma-4/E4B-it-Q4_0.gguf",
    url: "https://huggingface.co/ggml-org/gemma-4-E4B-it-GGUF/resolve/8903cb408c7df39cde2ed15fac397e6d7be92951/gemma-4-E4B-it-Q4_0.gguf",
    sha256: "a555b900214b477d8880e7832e0b8925e139b0159640036b09fe472b6f2097f2",
    size: 4_590_807_392,
    packing: Packing::Plain,
};

pub const ASSISTANT_PROJECTOR: Asset = Asset {
    path: "gemma-4/mmproj-E4B-it-Q8_0.gguf",
    url: "https://huggingface.co/ggml-org/gemma-4-E4B-it-GGUF/resolve/8903cb408c7df39cde2ed15fac397e6d7be92951/mmproj-gemma-4-E4B-it-Q8_0.gguf",
    sha256: "9257f21a0f5358204b4a612cff83fad2e56412f4f607f0049331ce60c0cf9d34",
    size: 559_874_848,
    packing: Packing::Plain,
};

/// Gemma 4 E2B, 4-bit, and its vision projector.
pub const ASSISTANT_LIGHT_MODEL: Asset = Asset {
    path: "gemma-4/E2B-it-Q4_0.gguf",
    url: "https://huggingface.co/ggml-org/gemma-4-E2B-it-GGUF/resolve/2a8538c2e2d4687953a86c422c7c623cfd022880/gemma-4-E2B-it-Q4_0.gguf",
    sha256: "8e30dff3ac4c8434c49a7036fa15564bdbb6044e42bf04550bf1a096ad7e6a52",
    size: 2_841_481_184,
    packing: Packing::Plain,
};

pub const ASSISTANT_LIGHT_PROJECTOR: Asset = Asset {
    path: "gemma-4/mmproj-E2B-it-Q8_0.gguf",
    url: "https://huggingface.co/ggml-org/gemma-4-E2B-it-GGUF/resolve/2a8538c2e2d4687953a86c422c7c623cfd022880/mmproj-gemma-4-E2B-it-Q8_0.gguf",
    sha256: "042cc2561806cd3b5cb5efb25cab76911e3100c43cc09d854904f921924b1429",
    size: 557_368_096,
    packing: Packing::Plain,
};

const ASSISTANT: [Asset; 2] = [ASSISTANT_MODEL, ASSISTANT_PROJECTOR];
const ASSISTANT_LIGHT: [Asset; 2] = [ASSISTANT_LIGHT_MODEL, ASSISTANT_LIGHT_PROJECTOR];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_asset_is_pinned_and_kept_apart() {
        let mut paths = Vec::new();
        for asset in IMAGE_TEXT
            .iter()
            .chain(&MEANING)
            .chain(&ASSISTANT)
            .chain(&ASSISTANT_LIGHT)
            .chain(RUNTIME.iter())
            .chain(LLAMA_SERVER.iter())
        {
            assert_eq!(asset.sha256.len(), 64, "{}", asset.path);
            assert!(asset.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()));
            assert!(asset.url.starts_with("https://"), "{}", asset.url);
            assert!(!paths.contains(&asset.path), "{} twice", asset.path);
            paths.push(asset.path);
        }
    }

    #[test]
    fn weights_sit_beside_their_graph() {
        let folder = |asset: &Asset| asset.path.rsplit_once('/').map(|(folder, _)| folder);
        assert_eq!(folder(&TEXT_ENCODER), folder(&TEXT_ENCODER_WEIGHTS));
        assert_eq!(
            TEXT_ENCODER_WEIGHTS.path,
            format!("{}_data", TEXT_ENCODER.path)
        );
        assert_eq!(
            IMAGE_ENCODER_WEIGHTS.path,
            format!("{}_data", IMAGE_ENCODER.path)
        );
    }

    #[test]
    fn urls_point_at_pinned_revisions() {
        for asset in IMAGE_TEXT
            .iter()
            .chain(&MEANING)
            .chain(&ASSISTANT)
            .chain(&ASSISTANT_LIGHT)
        {
            assert!(!asset.url.contains("/main/"), "{}", asset.url);
        }
    }
}
