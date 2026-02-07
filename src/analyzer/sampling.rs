// src/analyzer/sampling.rs
use crate::utils::io::validate_regular_file;
use crate::CompressionError;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::PathBuf;

pub fn sample_file(path: &PathBuf, _sample_size: usize) -> Result<Vec<u8>, CompressionError> {
    validate_regular_file(path)?;
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    // Get file size
    let file_size = reader.get_ref().metadata()?.len() as usize;

    // Calculate the middle position for sampling
    let block_size = 4096; // 4KB block
    let middle_pos = if file_size <= block_size {
        0 // Start from beginning if file is smaller than block size
    } else {
        (file_size - block_size) / 2 // Middle position that allows full block
    };

    // Seek to the middle position
    reader.seek(SeekFrom::Start(middle_pos as u64))?;

    // Read the 4KB block (or whatever is left if the file is smaller)
    let mut block = vec![0; block_size];
    let bytes_read = reader.read(&mut block)?;
    block.truncate(bytes_read);

    Ok(block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_sample_file_large_enough() {
        // Create a test file with more than 4KB content
        let mut temp_file = NamedTempFile::new().unwrap();
        let content: Vec<u8> = (0..8192).map(|i| (i % 256) as u8).collect(); // 8KB of data
        temp_file.write_all(&content).unwrap();
        temp_file.flush().unwrap();

        let result = sample_file(&temp_file.path().to_path_buf(), 10 * 1024 * 1024);
        assert!(result.is_ok());

        let sample = result.unwrap();
        assert_eq!(sample.len(), 4096); // Should sample 4KB block
    }

    #[test]
    fn test_sample_file_smaller_than_block() {
        // Create a test file with less than 4KB content
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Small content").unwrap();
        temp_file.flush().unwrap();

        let result = sample_file(&temp_file.path().to_path_buf(), 10 * 1024 * 1024);
        assert!(result.is_ok());

        let sample = result.unwrap();
        assert_eq!(sample.len(), b"Small content".len()); // Should return all content
    }

    #[test]
    fn test_sample_file_nonexistent() {
        let nonexistent_path = PathBuf::from("/non/existent/file.txt");
        let result = sample_file(&nonexistent_path, 10 * 1024 * 1024);
        assert!(result.is_err());
    }
}
