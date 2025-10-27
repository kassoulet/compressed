use clap::Parser;
use console::style;
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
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

fn run_analysis(args: Args) -> Result<(), compressed::CompressionError> {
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

fn output_json(analysis: &compressed::FileAnalysis) -> Result<(), std::io::Error> {
    let output = serde_json::to_string_pretty(analysis)?;
    println!("{}", output);
    Ok(())
}

fn output_text(analysis: &compressed::FileAnalysis) -> Result<(), std::io::Error> {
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
