// src/detector/mod.rs
pub mod signatures;

use crate::{CompressionError, CompressionFormat};
use std::path::PathBuf;

pub struct Detector;

impl Detector {
    pub fn detect_format(path: &PathBuf) -> Result<Option<CompressionFormat>, CompressionError> {
        signatures::detect_format_by_signature(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_detector_detect_format_gzip() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(&[0x1F, 0x8B]).unwrap();
        temp_file.flush().unwrap();

        let result = Detector::detect_format(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Gzip)));
    }

    #[test]
    fn test_detector_detect_format_nonexistent() {
        let nonexistent_path = PathBuf::from("/non/existent/file.txt");
        let result = Detector::detect_format(&nonexistent_path);
        assert!(result.is_err());
    }
}
