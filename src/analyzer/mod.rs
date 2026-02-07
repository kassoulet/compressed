// src/analyzer/mod.rs
pub mod compression;
pub mod entropy;
pub mod sampling;

use crate::utils::io::validate_regular_file;
use crate::{CompressionError, FileAnalysis};
use std::path::PathBuf;

pub struct Analyzer;

impl Analyzer {
    pub fn analyze_file(path: PathBuf) -> Result<FileAnalysis, CompressionError> {
        // Validate that it's a regular file
        validate_regular_file(&path)?;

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_analyzer_analyze_file() {
        // Create a test file with some content
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file
            .write_all(b"This is some content for testing the analyzer")
            .unwrap();
        temp_file.flush().unwrap();

        let result = Analyzer::analyze_file(temp_file.path().to_path_buf());
        assert!(result.is_ok());

        let analysis = result.unwrap();
        assert_eq!(analysis.path, temp_file.path());
        assert!(analysis.entropy >= 0.0);
        assert!(analysis.compression_ratios.min >= 0.0);
        assert!(analysis.compression_ratios.mid >= 0.0);
        assert!(analysis.compression_ratios.max >= 0.0);
    }
}
