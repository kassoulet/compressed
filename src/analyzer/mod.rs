// src/analyzer/mod.rs
pub mod sampling;
pub mod compression;
pub mod entropy;

use crate::{FileAnalysis, CompressionError};
use std::path::PathBuf;

pub struct Analyzer;

impl Analyzer {
    pub fn analyze_file(path: PathBuf) -> Result<FileAnalysis, CompressionError> {
        // Sample the file (using 10MB max sample size)
        let sample = sampling::sample_file(&path, 10 * 1024 * 1024)?; // 10MB cap for sampling
        
        // Calculate entropy
        let entropy = entropy::calculate_entropy(&sample);
        
        // Test compression
        let compression_ratios = compression::test_compression(&sample)?;
        
        // Create the analysis result
        let mut analysis = FileAnalysis::new(path);
        analysis.entropy = entropy;
        analysis.compression_ratios = compression_ratios;
        
        Ok(analysis)
    }
}