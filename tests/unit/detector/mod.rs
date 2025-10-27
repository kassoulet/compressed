#[cfg(test)]
mod tests {
    use std::io::Write;
    use tempfile::NamedTempFile;
    use compressible::{CompressionFormat, detector::signatures};

    #[test]
    fn test_gzip_detection() {
        // Create a mock gzip file (with proper header)
        let mut temp_file = NamedTempFile::new().unwrap();
        // Write gzip magic number: 1f 8b
        temp_file.write_all(&[0x1F, 0x8B]).unwrap();
        temp_file.flush().unwrap();
        
        let result = signatures::detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Gzip)));
    }

    #[test]
    fn test_zip_detection() {
        // Create a mock zip file (with proper header)
        let mut temp_file = NamedTempFile::new().unwrap();
        // Write zip magic number: 50 4B 03 04
        temp_file.write_all(&[0x50, 0x4B, 0x03, 0x04]).unwrap();
        temp_file.flush().unwrap();
        
        let result = signatures::detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Zip)));
    }

    #[test]
    fn test_bz2_detection() {
        // Create a mock bz2 file (with proper header)
        let mut temp_file = NamedTempFile::new().unwrap();
        // Write bz2 magic number: 42 5A 68
        temp_file.write_all(&[0x42, 0x5A, 0x68]).unwrap();
        temp_file.flush().unwrap();
        
        let result = signatures::detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Bz2)));
    }

    #[test]
    fn test_xz_detection() {
        // Create a mock xz file (with proper header)
        let mut temp_file = NamedTempFile::new().unwrap();
        // Write xz magic number: FD 37 7A 58 5A 00
        temp_file.write_all(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]).unwrap();
        temp_file.flush().unwrap();
        
        let result = signatures::detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(matches!(result, Some(CompressionFormat::Xz)));
    }

    #[test]
    fn test_non_compressed_file() {
        // Create a regular text file
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Regular text file").unwrap();
        temp_file.flush().unwrap();
        
        let result = signatures::detect_format_by_signature(&temp_file.path().to_path_buf()).unwrap();
        assert!(result.is_none());
    }
}