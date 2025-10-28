// src/utils/io.rs
use crate::CompressionError;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::PathBuf;

pub fn read_file_to_end(path: &PathBuf) -> Result<Vec<u8>, CompressionError> {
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
    }
}
