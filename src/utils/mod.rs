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
