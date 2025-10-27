#[cfg(test)]
mod tests {
    use crate::analyzer::{entropy, compression, sampling};
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_entropy_calculation() {
        // Test with highly compressible data (repeated characters)
        let data = b"AAAAAAAAAAAAAAAAAAAA"; // All same characters
        let entropy = entropy::calculate_entropy(data);
        assert!(entropy < 1.0); // Should be very low entropy
        
        // Test with random-looking data
        let data = b"ABCDEFGH"; // Different characters
        let entropy = entropy::calculate_entropy(data);
        assert!(entropy > 2.0); // Should be higher entropy
        
        // Test with empty data
        let data = b"";
        let entropy = entropy::calculate_entropy(data);
        assert_eq!(entropy, 0.0);
    }

    #[test]
    fn test_compression_ratios() {
        // Test with highly compressible data
        let data = vec![b'A'; 1000]; // 1000 identical bytes
        let ratios = compression::test_compression(&data).unwrap();
        
        assert!(ratios.mid < 0.1);  // Should compress very well
        
        // Test with incompressible data (random bytes)
        let data: Vec<u8> = (0..1000).map(|_| rand::random()).collect();
        let ratios = compression::test_compression(&data).unwrap();
        
        assert!(ratios.mid > 0.9);  // Should not compress well
    }

    #[test]
    fn test_file_sampling() {
        // Create a temporary file with known content
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = b"This is test content for sampling.";
        temp_file.write_all(content).unwrap();
        temp_file.flush().unwrap();
        
        // Test sampling
        let sample = sampling::sample_file(&temp_file.path().to_path_buf(), 1024).unwrap();
        
        // The sample should be valid
        assert!(!sample.is_empty());
        // Note: with our new implementation, the sample size depends on file size and may not be limited to 1024
        assert!(sample.len() <= content.len());
    }
}