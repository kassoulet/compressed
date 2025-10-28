# Compressed

Compressed is a Rust command-line tool for analyzing file compressibility and entropy. It helps determine how well a file can be compressed using the zstd compression algorithm and provides insights into the entropy of the file's data.

## Features

- Calculate entropy of files to measure randomness
- Test compression ratio at zstd compression level 6
- Detect common compressed file formats (gzip, zip, bz2, xz)
- JSON output option for integration with other tools
- Support for large files through sampling (single 4KB block from the middle of the file)
- Process multiple files in a single command
- Single-line output format for easy parsing
- Color-coded output for quick visual assessment

## Installation

To build and install compressed, you'll need Rust 1.75 or later:

```bash
# Clone the repository
git clone https://github.com/kassoulet/compressed.git
cd compressed

# Build in release mode
cargo build --release

# Run directly
cargo run -- [options] <file_path1> [file_path2] ...
```

## Usage

Basic usage:
```bash
# Analyze a single file
cargo run -- path/to/your/file.txt

# Analyze multiple files
cargo run -- path/to/file1.txt path/to/file2.bin path/to/file3.pdf

# Analyze with compression format detection
cargo run -- --detect-compression path/to/your/file.txt

# Output results in JSON format (results for each file separately)
cargo run -- --json path/to/your/file.txt
```

### Command Line Options

- `file_paths`: Paths to the files to analyze (one or more required)
- `--detect-compression`: Detect and report the compression format of the file
- `--json`: Output results in JSON format

## Output

The tool provides a single line of output for each file in the format:
`{marker} {entropy} {compressability} {filename} {detected format}`

Where:
- `{marker}`: A check-mark (✓) if the file is already compressed (compression ratio >= 0.9) or a dash (-) if compressible (compression ratio < 0.9)
- `{entropy}`: Entropy formatted to one decimal place (x.y format, e.g., 3.9)
- `{compressability}`: Compression ratio as percentage (xx% format, right-aligned in 3 chars, e.g., " 99%", "  2%")
- `{filename}`: The name of the file being analyzed
- `{detected format}`: Detected compression format or empty string if no format is detected

The output uses color coding for quick visual assessment:
- For compressed files (ratio >= 0.9): The marker, entropy, and compressibility are shown in green
- For compressible files (ratio < 0.9): The marker is shown in red, while numbers remain in normal color

### Understanding the Results

- **Entropy**: Higher entropy indicates more randomness in the data, which typically means less compressibility. Lower entropy indicates more repetitive patterns, which can be compressed more effectively.
- **Compression Ratio**: Values less than 1.0 indicate compression (the compressed file is smaller than the original), while values greater than 1.0 indicate that the file expanded during compression. The closer to 0, the better the compression.

## Project Structure

```
src/
├── lib.rs                # Main library definitions
├── main.rs               # Command-line interface
├── analyzer/             # Core analysis functionality
│   ├── mod.rs            # Analyzer module
│   ├── compression.rs    # Compression testing utilities
│   ├── entropy.rs        # Entropy calculation utilities
│   └── sampling.rs       # File sampling utilities
├── detector/             # Compression format detection
└── utils/                # Utility functions
```

## Dependencies

- `clap`: For command-line argument parsing
- `zstd`: For compression algorithms
- `console`: For modern terminal interface and colors
- `serde`/`serde_json`: For serialization
- `thiserror`: For error handling
- `rand`: For random operations during testing

## Performance

- Maximum 10 seconds execution time regardless of file size
- Memory usage under 200MB
- Single 4KB block sampled from the middle of the file for analysis

## Testing

The project includes unit tests for all core functionality. Run tests with:

```bash
cargo test
```

## Code Coverage

This project maintains high code coverage (>90%) to ensure code quality and reliability. To run coverage analysis:

```bash
# Install cargo-tarpaulin
cargo install cargo-tarpaulin

# Run coverage analysis
cargo tarpaulin --verbose --workspace --out Xml
```

Current coverage status: **91.55%** (130/142 lines covered)

All modules have comprehensive test coverage:
- `analyzer/*`: 100% coverage
- `detector/*`: 100% coverage
- `utils/*`: 100% coverage
- `lib.rs`: 60% coverage
- `main.rs`: 80% coverage

The lower coverage in `lib.rs` and `main.rs` is primarily due to error handling paths that are difficult to trigger in tests, and boilerplate code for command-line argument parsing.

- Minimum 90% code coverage with unit, integration, and contract tests
- Test with both highly compressible and incompressible data

## License

This project is licensed under the MIT License - see the LICENSE file for details.
