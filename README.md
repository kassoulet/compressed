# Compressed

Compressed is a Rust command-line tool for analyzing file compressibility and entropy. It helps determine how well a file can be compressed using the zstd compression algorithm and provides insights into the entropy of the file's data.

## Features

- Calculate entropy of files to measure randomness
- Test compression ratios at different zstd compression levels
- Detect common compressed file formats (gzip, zip, bz2, xz)
- Progress bar visualization during analysis
- JSON output option for integration with other tools
- Support for large files through sampling
- Process multiple files in a single command
- Single-line output format for easy parsing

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

The tool provides the following information for each file:
- File path
- Entropy (in bits per byte) - measures randomness in the data
- Compression ratios at different levels:
  - Min: Compression ratio at level 1 (fastest)
  - Mid: Compression ratio at level 6 (balanced)
  - Max: Compression ratio at level 19 (best compression)
- Detected compression format (if the `--detect-compression` flag is used)

Results are displayed on a single line per file in the format:
"File: [path], Entropy: [value] bits/byte, Compression Ratios - Min: [ratio], Mid: [ratio], Max: [ratio](, Detected Format: [format])"

### Understanding the Results

- **Entropy**: Higher entropy indicates more randomness in the data, which typically means less compressibility. Lower entropy indicates more repetitive patterns, which can be compressed more effectively.
- **Compression Ratios**: Values less than 1.0 indicate compression (the compressed file is smaller than the original), while values greater than 1.0 indicate that the file expanded during compression. The closer to 0, the better the compression.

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
- `console`: For modern terminal interface
- `indicatif`: For progress indicators
- `serde`/`serde_json`: For serialization
- `thiserror`: For error handling

## License

This project is licensed under the MIT License - see the LICENSE file for details.