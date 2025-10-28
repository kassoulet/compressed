// src/utils/mod.rs
pub mod io;

use indicatif::{ProgressBar, ProgressStyle};

pub fn create_progress_bar(len: u64) -> ProgressBar {
    let pb = ProgressBar::new(len);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .unwrap(),
    );
    pb
}

/// Format file size in human-readable format (e.g., 1.2KB, 3.4MB, 5.6GB)
pub fn format_file_size(size: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = size as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        // For bytes, no decimal places
        format!("{}{}", size as u64, UNITS[unit_index])
    } else {
        // For KB and above, one decimal place
        format!("{:.1}{}", size, UNITS[unit_index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_progress_bar() {
        let _pb = create_progress_bar(100);
        // Just verify that the function doesn't panic and creates a progress bar
        assert!(true); // Basic test to cover the function
    }

    #[test]
    fn test_format_file_size_bytes() {
        assert_eq!(format_file_size(1), "1B");
        assert_eq!(format_file_size(100), "100B");
        assert_eq!(format_file_size(1023), "1023B");
    }

    #[test]
    fn test_format_file_size_kb() {
        assert_eq!(format_file_size(1024), "1.0KB");
        assert_eq!(format_file_size(2048), "2.0KB");
        assert_eq!(format_file_size(1536), "1.5KB");
    }

    #[test]
    fn test_format_file_size_mb() {
        assert_eq!(format_file_size(1024 * 1024), "1.0MB");
        assert_eq!(format_file_size(2 * 1024 * 1024), "2.0MB");
    }

    #[test]
    fn test_format_file_size_gb() {
        assert_eq!(format_file_size(1024 * 1024 * 1024), "1.0GB");
    }
}
