// src/analyzer/sampling.rs
use crate::CompressionError;
use std::path::PathBuf;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};

pub fn sample_file(path: &PathBuf, _sample_size: usize) -> Result<Vec<u8>, CompressionError> {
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