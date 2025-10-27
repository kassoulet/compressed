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
