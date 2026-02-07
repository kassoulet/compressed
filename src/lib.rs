//! Compressible library for analyzing file compressibility and entropy

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

pub mod analyzer;
pub mod detector;
pub mod utils;

#[derive(Debug, Error)]
pub enum CompressionError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Zstd error: {0}")]
    ZstdError(#[from] Box<dyn std::error::Error + Send + Sync>),
    #[error("File not found: {0}")]
    FileNotFoundError(String),
    #[error("Not a regular file: {0}")]
    NotARegularFile(String),
}

/// Represents the result of analyzing a file sample
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSample {
    pub entropy: f64,
    pub compression_ratios: CompressionRatios,
}

/// Represents compression ratios at different levels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionRatios {
    pub min: f64,
    pub mid: f64,
    pub max: f64,
}

impl CompressionRatios {
    pub fn new(min: f64, mid: f64, max: f64) -> Self {
        CompressionRatios { min, mid, max }
    }
}

/// Represents the overall analysis result for a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAnalysis {
    pub path: PathBuf,
    pub entropy: f64,
    pub compression_ratios: CompressionRatios,
    pub detected_format: Option<CompressionFormat>,
}

/// Possible compression formats that can be detected
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CompressionFormat {
    Gzip,
    Zip,
    Bz2,
    Xz,
}

impl FileAnalysis {
    pub fn new(path: PathBuf) -> Self {
        FileAnalysis {
            path,
            entropy: 0.0,
            compression_ratios: CompressionRatios::new(0.0, 0.0, 0.0),
            detected_format: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compression_ratios_new() {
        let ratios = CompressionRatios::new(0.1, 0.5, 0.9);
        assert_eq!(ratios.min, 0.1);
        assert_eq!(ratios.mid, 0.5);
        assert_eq!(ratios.max, 0.9);
    }

    #[test]
    fn test_file_analysis_new() {
        let path = PathBuf::from("/test/path.txt");
        let analysis = FileAnalysis::new(path.clone());

        assert_eq!(analysis.path, path);
        assert_eq!(analysis.entropy, 0.0);
        assert_eq!(analysis.compression_ratios.min, 0.0);
        assert_eq!(analysis.compression_ratios.mid, 0.0);
        assert_eq!(analysis.compression_ratios.max, 0.0);
        assert!(analysis.detected_format.is_none());
    }

    #[test]
    fn test_compression_error_io_error() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
        let compression_error = CompressionError::IoError(io_error);

        assert!(matches!(compression_error, CompressionError::IoError(_)));
    }

    #[test]
    fn test_compression_error_zstd_error() {
        let zstd_error: Box<dyn std::error::Error + Send + Sync> =
            Box::new(std::io::Error::new(std::io::ErrorKind::Other, "Zstd error"));
        let compression_error = CompressionError::ZstdError(zstd_error);

        assert!(matches!(compression_error, CompressionError::ZstdError(_)));
    }

    #[test]
    fn test_compression_error_file_not_found() {
        let compression_error = CompressionError::FileNotFoundError("test.txt".to_string());

        assert!(matches!(
            compression_error,
            CompressionError::FileNotFoundError(_)
        ));
    }

    #[test]
    fn test_compression_error_not_a_regular_file() {
        let compression_error = CompressionError::NotARegularFile("test_dir".to_string());

        assert!(matches!(
            compression_error,
            CompressionError::NotARegularFile(_)
        ));
    }
}
