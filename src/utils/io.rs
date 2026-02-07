// src/utils/io.rs
use crate::CompressionError;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::PathBuf;

pub fn validate_regular_file(path: &PathBuf) -> Result<(), CompressionError> {
    let metadata = std::fs::metadata(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CompressionError::FileNotFoundError(path.to_string_lossy().to_string())
        } else {
            CompressionError::IoError(e)
        }
    })?;

    if !metadata.is_file() {
        return Err(CompressionError::NotARegularFile(
            path.to_string_lossy().to_string(),
        ));
    }
    Ok(())
}

pub fn read_file_to_end(path: &PathBuf) -> Result<Vec<u8>, CompressionError> {
    validate_regular_file(path)?;
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer)?;

    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_read_file_to_end_success() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = b"Hello, world!";
        temp_file.write_all(content).unwrap();
        temp_file.flush().unwrap();

        let result = read_file_to_end(&temp_file.path().to_path_buf());
        assert!(result.is_ok());

        let buffer = result.unwrap();
        assert_eq!(buffer, content);
    }

    #[test]
    fn test_read_file_to_end_nonexistent() {
        let nonexistent_path = PathBuf::from("/non/existent/file.txt");
        let result = read_file_to_end(&nonexistent_path);
        assert!(result.is_err());
        if let Err(CompressionError::FileNotFoundError(path)) = result {
            assert!(path.contains("non/existent/file.txt"));
        } else {
            panic!("Expected FileNotFoundError");
        }
    }

    #[test]
    fn test_validate_regular_file_with_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = validate_regular_file(&temp_dir.path().to_path_buf());
        assert!(result.is_err());
        assert!(matches!(result, Err(CompressionError::NotARegularFile(_))));
    }
}
