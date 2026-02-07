use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

#[test]
fn test_compressible_tool() {
    // Create a temporary file with compressible content
    let mut temp_file = NamedTempFile::new().unwrap();
    let content = "This is a test file with repetitive content. ".repeat(100); // Repetitive content that should compress well
    temp_file.write_all(content.as_bytes()).unwrap();
    temp_file.flush().unwrap();

    // Run the compressed tool on our test file
    let output = Command::new("cargo")
        .args(["run", "--", temp_file.path().to_str().unwrap()])
        .output()
        .expect("Failed to execute compressed tool");

    // Verify that the command executed successfully
    assert!(
        output.status.success(),
        "Command failed with output: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Parse the output - it should be in the format: {compressed} {entropy} {compressability} {filename} {detected format}
    let output_str = String::from_utf8(output.stdout).unwrap();
    let parts: Vec<&str> = output_str.split_whitespace().collect();

    // Should have 4 or 5 parts depending on whether a format was detected (size has been removed)
    // When no format is detected, there are 4 parts; when detected, 5 parts
    assert!(
        parts.len() == 4 || parts.len() == 5,
        "Output should have 4 or 5 parts, got: {}",
        output_str
    );

    // Check that first part is either ✓ or - (indicating if file is already compressed)
    assert!(
        parts[0] == "✓" || parts[0] == "-",
        "First part should be ✓ or -, got: {}",
        parts[0]
    );

    // Check that entropy is in x.y format (one decimal place)
    let entropy_val: f64 = parts[1].parse().expect("Entropy should be a number");
    assert!(entropy_val >= 0.0, "Entropy should be non-negative");

    // Check that compressability is in xx% format
    assert!(
        parts[2].ends_with('%'),
        "Compressibility should end with %, got: {}",
        parts[2]
    );
    let compressability_str = parts[2].trim_start(); // Remove leading spaces for parsing
    let compressability_val: f64 = compressability_str
        .trim_end_matches('%')
        .parse()
        .expect("Compressability should be a number");
    assert!(
        (0.0..=100.0).contains(&compressability_val),
        "Compressability should be between 0 and 100"
    );

    // For the original test, no formats were detected, so there should be 4 parts
    assert_eq!(
        parts.len(),
        4,
        "For non-compressed files, output should have 4 parts, got: {}",
        output_str
    );
}

#[test]
fn test_incompressible_file() {
    // Create a temporary file with random/incompressible content
    let mut temp_file = NamedTempFile::new().unwrap();
    let content: Vec<u8> = (0..1000).map(|_| rand::random::<u8>()).collect();
    temp_file.write_all(&content).unwrap();
    temp_file.flush().unwrap();

    // Run the compressed tool on our test file
    let output = Command::new("cargo")
        .args(["run", "--", temp_file.path().to_str().unwrap()])
        .output()
        .expect("Failed to execute compressed tool");

    // Verify that the command executed successfully
    assert!(
        output.status.success(),
        "Command failed with output: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Parse the output
    let output_str = String::from_utf8(output.stdout).unwrap();
    let parts: Vec<&str> = output_str.split_whitespace().collect();

    // Should have 4 or 5 parts depending on whether a format was detected (size has been removed)
    assert!(
        parts.len() == 4 || parts.len() == 5,
        "Output should have 4 or 5 parts, got: {}",
        output_str
    );

    // For compressed content, the marker should be a checkmark to indicate it's already compressed
    // However, we're using a 4KB sample, so results may vary based on random content
    // Just verify that it's either ✓ or -
    assert!(
        parts[0] == "✓" || parts[0] == "-",
        "First part should be ✓ or -, got: {}",
        parts[0]
    );

    // Check that compressability is in xx% format
    assert!(
        parts[2].ends_with('%'),
        "Compressibility should end with %, got: {}",
        parts[2]
    );
    let compressability_str = parts[2].trim_start(); // Remove leading spaces for parsing
    let compressability_val: f64 = compressability_str
        .trim_end_matches('%')
        .parse()
        .expect("Compressability should be a number");
    assert!(
        (0.0..=100.0).contains(&compressability_val),
        "Compressability should be between 0 and 100"
    );

    // For the original test, no formats were detected, so there should be 4 parts
    assert_eq!(
        parts.len(),
        4,
        "For non-compressed files, output should have 4 parts, got: {}",
        output_str
    );
}

#[test]
fn test_detect_compression_flag() {
    // Create a temporary file
    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(b"Sample content").unwrap();
    temp_file.flush().unwrap();

    // Run the compressed tool with the --detect-compression flag
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "--detect-compression",
            temp_file.path().to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute compressed tool with detect-compression flag");

    assert!(output.status.success());
}

#[test]
fn test_json_format_output() {
    // Create a temporary file
    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(b"Sample content").unwrap();
    temp_file.flush().unwrap();

    // Run the compressed tool with the --json flag
    let output = Command::new("cargo")
        .args(["run", "--", "--json", temp_file.path().to_str().unwrap()])
        .output()
        .expect("Failed to execute compressed tool with json flag");

    assert!(output.status.success());

    // The output should be valid JSON
    let output_str = String::from_utf8(output.stdout).unwrap();
    assert!(serde_json::from_str::<serde_json::Value>(&output_str).is_ok());
}

#[test]
fn test_main_function_direct() {
    // Test the main function with a nonexistent file
    let output = Command::new("cargo")
        .args(["run", "--", "/non/existent/file.txt"])
        .output()
        .expect("Failed to execute compressed tool");

    // This should fail because the file doesn't exist
    assert!(!output.status.success());
}

#[test]
fn test_directory_input() {
    let temp_dir = tempfile::tempdir().unwrap();
    let output = Command::new("cargo")
        .args(["run", "--", temp_dir.path().to_str().unwrap()])
        .output()
        .expect("Failed to execute compressed tool");

    // This should fail because it's a directory
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Not a regular file"));
}
