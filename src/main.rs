use clap::Parser;
use console::style;
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Paths to the files to analyze
    #[arg(value_parser)]
    file_paths: Vec<PathBuf>,

    /// Show detected compression format
    #[arg(long)]
    detect_compression: bool,

    /// Output in JSON format
    #[arg(long)]
    json: bool,
}

fn main() {
    let args = Args::parse();

    match run_analysis(args) {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

pub fn run_analysis(args: Args) -> Result<(), compressed::CompressionError> {
    // Process each file
    for file_path in &args.file_paths {
        // Perform file analysis
        let mut analysis = compressed::analyzer::Analyzer::analyze_file(file_path.clone())?;

        // Optionally detect compression format
        if args.detect_compression {
            analysis.detected_format =
                compressed::detector::Detector::detect_format(&analysis.path)?;
        }

        // Output results
        if args.json {
            output_json(&analysis)?;
        } else {
            output_text(&analysis)?;
        }
    }

    Ok(())
}

pub fn output_json(analysis: &compressed::FileAnalysis) -> Result<(), std::io::Error> {
    let output = serde_json::to_string_pretty(analysis)?;
    println!("{}", output);
    Ok(())
}

pub fn output_text(analysis: &compressed::FileAnalysis) -> Result<(), std::io::Error> {
    // Determine if the file is already compressed based on the compression ratio
    let is_already_compressed = analysis.compression_ratios.mid >= 0.9; // If compression ratio is >= 0.9, likely already compressed

    // Format entropy to one decimal place (x.y format)
    let entropy_formatted = format!("{:.1}", analysis.entropy);

    // Format compressibility to percentage (xx% format)
    // For compression ratio, values > 1.0 indicate expansion due to overhead (especially common with small samples)
    let compressibility_val = analysis.compression_ratios.mid;
    let compressibility_percentage = (compressibility_val * 100.0).round() as u32;
    // Cap at 99% to avoid misleading very high percentages due to compression overhead
    let capped_percentage = std::cmp::min(compressibility_percentage, 99);
    let compressibility_formatted = format!("{:>3}%", capped_percentage); // Right-align the percentage in 3 characters (e.g. "  2%", " 99%", "100%")

    // Get the filename
    let filename = analysis
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("<unknown>");

    // Get detected format
    let detected_format = match &analysis.detected_format {
        Some(format) => match format {
            compressed::CompressionFormat::Gzip => "gzip",
            compressed::CompressionFormat::Zip => "zip",
            compressed::CompressionFormat::Bz2 => "bz2",
            compressed::CompressionFormat::Xz => "xz",
        },
        None => "", // Empty string instead of "none"
    };

    // Apply colors based on compression status
    let (marker_style, entropy_style, compressibility_style, filename_style, detected_format_style) =
        if is_already_compressed {
            // For compressed files: use green color for everything that should be colored
            (
                style("✓").green(),
                style(entropy_formatted).green(),
                style(compressibility_formatted).green(),
                style(filename),        // no color for filename
                style(detected_format), // no color for detected format
            )
        } else {
            // For compressible files: use red only for the status, keep numbers in normal color
            (
                style("-").red(),
                style(entropy_formatted),         // no color for entropy
                style(compressibility_formatted), // no color for compressibility
                style(filename),                  // no color for filename
                style(detected_format),           // no color for detected format
            )
        };

    println!(
        "{} {} {} {} {}",
        marker_style, entropy_style, compressibility_style, filename_style, detected_format_style
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_output_text_compressed_file() {
        // Create a mock FileAnalysis with high compression ratio (compressed file)
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();

        let analysis = compressed::FileAnalysis {
            path: temp_file.path().to_path_buf(),
            entropy: 5.0,
            compression_ratios: compressed::CompressionRatios::new(0.1, 0.95, 0.2), // High mid compression ratio
            detected_format: None,
        };

        // Test that this doesn't panic and produces output
        assert!(output_text(&analysis).is_ok());
    }

    #[test]
    fn test_output_text_compressible_file() {
        // Create a mock FileAnalysis with low compression ratio (compressible file)
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();

        let analysis = compressed::FileAnalysis {
            path: temp_file.path().to_path_buf(),
            entropy: 3.0,
            compression_ratios: compressed::CompressionRatios::new(0.9, 0.5, 0.8), // Low mid compression ratio
            detected_format: None,
        };

        // Test that this doesn't panic and produces output
        assert!(output_text(&analysis).is_ok());
    }

    #[test]
    fn test_output_text_with_detected_format() {
        // Create a mock FileAnalysis with detected format
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();

        let analysis = compressed::FileAnalysis {
            path: temp_file.path().to_path_buf(),
            entropy: 2.5,
            compression_ratios: compressed::CompressionRatios::new(0.9, 0.95, 0.8),
            detected_format: Some(compressed::CompressionFormat::Gzip),
        };

        // Test that this doesn't panic and produces output
        assert!(output_text(&analysis).is_ok());
    }

    #[test]
    fn test_output_json() {
        // Create a mock FileAnalysis
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();

        let analysis = compressed::FileAnalysis {
            path: temp_file.path().to_path_buf(),
            entropy: 4.2,
            compression_ratios: compressed::CompressionRatios::new(0.8, 0.7, 0.6),
            detected_format: Some(compressed::CompressionFormat::Zip),
        };

        // Test that JSON output doesn't panic
        assert!(output_json(&analysis).is_ok());
    }

    #[test]
    fn test_run_analysis_with_json_output() {
        // Create a test file
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();
        temp_file.flush().unwrap();

        // Create args with JSON output
        let args = Args {
            file_paths: vec![temp_file.path().to_path_buf()],
            detect_compression: false,
            json: true,
        };

        // Test that run_analysis doesn't panic
        assert!(run_analysis(args).is_ok());
    }

    #[test]
    fn test_run_analysis_with_text_output() {
        // Create a test file
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();
        temp_file.flush().unwrap();

        // Create args with text output
        let args = Args {
            file_paths: vec![temp_file.path().to_path_buf()],
            detect_compression: false,
            json: false,
        };

        // Test that run_analysis doesn't panic
        assert!(run_analysis(args).is_ok());
    }

    #[test]
    fn test_run_analysis_with_compression_detection() {
        // Create a test file
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();
        temp_file.flush().unwrap();

        // Create args with compression detection
        let args = Args {
            file_paths: vec![temp_file.path().to_path_buf()],
            detect_compression: true,
            json: false,
        };

        // Test that run_analysis doesn't panic
        assert!(run_analysis(args).is_ok());
    }

    #[test]
    fn test_run_analysis_with_nonexistent_file() {
        // Create args with a nonexistent file
        let args = Args {
            file_paths: vec![PathBuf::from("/non/existent/file.txt")],
            detect_compression: false,
            json: false,
        };

        // Test that run_analysis returns an error for nonexistent file
        assert!(run_analysis(args).is_err());
    }
}
