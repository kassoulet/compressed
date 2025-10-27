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
