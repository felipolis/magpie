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

use crate::asset::{Asset, Packing};

/// What the user can turn on, each with the files it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// Reading the text in copied images, so searching finds them.
    ImageText,
    /// Searching texts and images by what they mean.
    Meaning,
}

impl Feature {
    pub const ALL: [Self; 2] = [Self::ImageText, Self::Meaning];

    /// Every file the feature needs, the runtime included; `None` where no
    /// runtime exists for this computer.
    #[must_use]
    pub fn assets(self) -> Option<Vec<Asset>> {
        let runtime = RUNTIME?;
        let models: &[Asset] = match self {
            Self::ImageText => &IMAGE_TEXT,
            Self::Meaning => &MEANING,
        };
        Some([&[runtime], models].concat())
    }

    /// How many bytes turning the feature on downloads at most.
    #[must_use]
    pub fn download_size(self) -> Option<u64> {
        self.assets()
            .map(|assets| assets.iter().map(|asset| asset.size).sum())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_asset_is_pinned_and_kept_apart() {
        let mut paths = Vec::new();
        for asset in IMAGE_TEXT.iter().chain(&MEANING).chain(RUNTIME.iter()) {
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
        for asset in IMAGE_TEXT.iter().chain(&MEANING) {
            assert!(!asset.url.contains("/main/"), "{}", asset.url);
        }
    }
}
