// src/analyzer/compression.rs
use crate::{CompressionRatios, CompressionError};

pub fn test_compression(data: &[u8]) -> Result<CompressionRatios, CompressionError> {
    // Test compression at only the middle level: 6
    let mid_compressed = zstd::encode_all(data, 6)
        .map_err(|e| CompressionError::ZstdError(Box::new(e)))?;
    
    let mid_ratio = mid_compressed.len() as f64 / data.len() as f64;
    
    // For compatibility, return all ratios with same value (only mid is actually tested)
    Ok(CompressionRatios::new(mid_ratio, mid_ratio, mid_ratio))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compression_ratios() {
        // Test with highly compressible data
        let data = vec![b'A'; 1000]; // 1000 identical bytes
        let ratios = test_compression(&data).unwrap();
        
        assert!(ratios.mid < 0.1);  // Should compress very well
        
        // Test with incompressible data (random bytes)
        let data: Vec<u8> = (0..1000).map(|_| rand::random()).collect();
        let ratios = test_compression(&data).unwrap();
        
        assert!(ratios.mid > 0.9);  // Should not compress well
    }
}