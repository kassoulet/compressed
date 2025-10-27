// src/analyzer/entropy.rs
use std::collections::HashMap;

pub fn calculate_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }

    // Count frequency of each byte value (0-255)
    let mut frequency_map = HashMap::new();
    for &byte in data {
        *frequency_map.entry(byte).or_insert(0) += 1;
    }

    // Calculate entropy using Shannon entropy formula
    let mut entropy = 0.0;
    let data_len = data.len() as f64;
    
    for &count in frequency_map.values() {
        let probability = count as f64 / data_len;
        if probability > 0.0 {
            entropy -= probability * probability.log2();
        }
    }
    
    entropy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entropy_calculation() {
        // Test with highly compressible data (repeated characters)
        let data = b"AAAAAAAAAAAAAAAAAAAA"; // All same characters
        let entropy = calculate_entropy(data);
        assert!(entropy < 1.0); // Should be very low entropy
        
        // Test with random-looking data
        let data = b"ABCDEFGH"; // Different characters
        let entropy = calculate_entropy(data);
        assert!(entropy > 2.0); // Should be higher entropy
        
        // Test with empty data
        let data = b"";
        let entropy = calculate_entropy(data);
        assert_eq!(entropy, 0.0);
    }
}