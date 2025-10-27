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