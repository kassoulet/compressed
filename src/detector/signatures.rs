// src/detector/signatures.rs
use crate::utils::io::validate_regular_file;
use crate::{CompressionError, CompressionFormat};
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

pub fn detect_format_by_signature(
    path: &PathBuf,
) -> Result<Option<CompressionFormat>, CompressionError> {
    validate_regular_file(path)?;
    let mut file = File::open(path)?;

    // Read the first 10 bytes to check for magic numbers
    let mut buffer = [0; 10];
    let bytes_read = file.read(&mut buffer)?;

    if bytes_read < 2 {
        return Ok(None);
    }

    let signature = &buffer[..bytes_read];

    // Check for different compression signatures
    if signature.len() >= 2 && signature[0] == 0x1F && signature[1] == 0x8B {
        return Ok(Some(CompressionFormat::Gzip));
    }

    if signature.len() >= 4
        && signature[0] == 0x50
        && signature[1] == 0x4B
        && (signature[2] == 0x03 || signature[2] == 0x05 || signature[2] == 0x07)
        && (signature[3] == 0x04 || signature[3] == 0x06 || signature[3] == 0x08)
    {
        return Ok(Some(CompressionFormat::Zip));
    }

    if signature.len() >= 3 && signature[0] == 0x42 && signature[1] == 0x5A && signature[2] == 0x68
    {
        return Ok(Some(CompressionFormat::Bz2));
    }

    if signature.len() >= 6
        && signature[0] == 0xFD
        && signature[1] == 0x37
        && signature[2] == 0x7A
        && signature[3] == 0x58
        && signature[4] == 0x5A
        && signature[5] == 0x00
    {
        return Ok(Some(CompressionFormat::Xz));
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_gzip_detection() {
        // Create a mock gzip file (with proper header)
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        // Write gzip magic number: 1f 8b
        temp_file.write_all(&[0x1F, 0x8B]).unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Gzip)));
    }

    #[test]
    fn test_zip_detection() {
        // Create a mock zip file (with proper header)
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        // Write zip magic number: 50 4B 03 04
        temp_file.write_all(&[0x50, 0x4B, 0x03, 0x04]).unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Zip)));
    }

    #[test]
    fn test_bz2_detection() {
        // Create a mock bz2 file (with proper header)
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        // Write bz2 magic number: 42 5A 68
        temp_file.write_all(&[0x42, 0x5A, 0x68]).unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Bz2)));
    }

    #[test]
    fn test_xz_detection() {
        // Create a mock xz file (with proper header)
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        // Write xz magic number: FD 37 7A 58 5A 00
        temp_file
            .write_all(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00])
            .unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Xz)));
    }

    #[test]
    fn test_non_compressed_file() {
        // Create a regular text file
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        temp_file.write_all(b"Regular text file").unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_short_file() {
        // Create a file with less than 2 bytes
        let mut temp_file = ::tempfile::NamedTempFile::new().unwrap();
        temp_file.write_all(b"A").unwrap();
        temp_file.flush().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_empty_file() {
        // Create an empty file
        let temp_file = ::tempfile::NamedTempFile::new().unwrap();

        let result = detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_nonexistent_file() {
        let nonexistent_path = PathBuf::from("/non/existent/file.txt");
        let result = detect_format_by_signature(&nonexistent_path);
        assert!(result.is_err());
    }
}
