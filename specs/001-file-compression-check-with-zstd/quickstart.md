# Quickstart Guide: File Compression Checker

## Prerequisites

- Rust 1.75 or later
- Cargo (comes with Rust)
- Git (for version control)

## Setup

### 1. Clone the Repository
```bash
git clone <repository-url>
cd <repository-name>
```

### 2. Verify Rust Installation
```bash
rustc --version
cargo --version
```

### 3. Install Dependencies
```bash
cargo build
```

This will download and compile all necessary dependencies.

## Building the Tool

### Development Build
```bash
cargo build
```

The executable will be available at `target/debug/compressible`.

### Release Build
```bash
cargo build --release
```

The optimized executable will be available at `target/release/compressible`.

## Running the Tool

### Basic Usage
```bash
# Analyze a file for compressibility
./target/debug/compressible /path/to/your/file

# With compression format detection enabled
./target/debug/compressible /path/to/your/file --detect-compression

# Get JSON output format
./target/debug/compressible /path/to/your/file --json

# View help with examples
./target/debug/compressible --help
```

### Command Line Options
```bash
compressible [OPTIONS] <FILE_PATHS>...

ARGS:
    <FILE_PATHS>...    One or more paths to the files to analyze

OPTIONS:
    -d, --detect-compression    Enable detection of known compression formats (gzip, zip, bz2, xz)
    -j, --json                  Output results in JSON format instead of human-readable text
    -h, --help                  Print help information with examples
    -V, --version               Print version information
```

### Modern CLI Features
The tool follows Ruff best practices for CLI applications:
- Clean, console-based interface without panels or complex UI elements
- Responsive design with single-line in-place updating progress indicators for long-running operations
- Results displayed on a single line after analysis completes
- Intuitive command structure with helpful error messages
- Consistent with Unix conventions for input/output streams

## Running Tests

### Unit Tests
```bash
cargo test
```

### Specific Test Categories
```bash
# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test integration

# Run tests with specific name pattern
cargo test entropy
```

### Coverage Testing
```bash
# Install coverage tool
cargo install cargo-tarpaulin

# Run tests with coverage
cargo tarpaulin --verbose --workspace --out Html

# View coverage report
open tarpaulin-report.html
```

### Test Requirements
- All functionality must be covered by unit tests with minimum 90% code coverage
- Include entropy calculation tests with known input data
- Verify compression detection with sample files of known formats
- Test error handling for unreadable files

## Project Structure

```
src/
├── lib.rs              # Library entry point with core functionality
├── main.rs             # CLI wrapper/main entry point
├── analyzer/           # File analysis module
│   ├── mod.rs
│   ├── entropy.rs      # Entropy calculation functionality
│   ├── compression.rs  # Zstd compression testing
│   └── sampling.rs     # File sampling logic
├── detector/           # Compression algorithm detection
│   ├── mod.rs
│   └── signatures.rs   # Known compression algorithm signatures
└── utils/              # Utility functions
    ├── mod.rs
    └── io.rs           # File I/O operations

tests/
├── unit/               # Unit tests for individual components
├── integration/        # Integration tests for full workflows
└── contract/           # Contract tests for CLI interface

.github/
└── workflows/
    ├── test.yml        # CI workflow for running tests
    ├── coverage.yml    # Coverage checking workflow
    └── release.yml     # Release build workflow
```

## Example Usage

### Analyze a single file:
```bash
./target/debug/compressible sample.txt
```

Expected output:
```
File: sample.txt [Progress: 85% - 8.5/10MB @ 1.2MB/s - ETA 1.2s] [Complete in 2.5s]
```
Followed by the single-line result:
```
File: "sample.txt", Entropy: 4.2 bits/byte, Compression Ratios - Min: 0.88, Mid: 0.82, Max: 0.79
```

### Analyze multiple files:
```bash
./target/debug/compressible sample1.txt sample2.txt sample3.txt
```

Expected output:
```
File: sample1.txt [Progress: 85% - 8.5/10MB @ 1.2MB/s - ETA 1.2s] [Complete in 2.5s]
File: sample2.txt [Progress: 90% - 9.0/10MB @ 1.1MB/s - ETA 0.9s] [Complete in 2.2s]
File: sample3.txt [Progress: 75% - 7.5/10MB @ 1.3MB/s - ETA 1.9s] [Complete in 1.8s]
```
Followed by the single-line results:
```
File: "sample1.txt", Entropy: 4.2 bits/byte, Compression Ratios - Min: 0.88, Mid: 0.82, Max: 0.79
File: "sample2.txt", Entropy: 3.1 bits/byte, Compression Ratios - Min: 0.91, Mid: 0.87, Max: 0.85
File: "sample3.txt", Entropy: 7.9 bits/byte, Compression Ratios - Min: 1.02, Mid: 1.02, Max: 1.01
```

### Analyze with JSON output:
```bash
./target/debug/compressible sample.txt --json
```

Expected output:
```json
{
  "path": "sample.txt",
  "entropy": 4.2,
  "compression_ratios": {
    "min": 0.88,
    "mid": 0.82,
    "max": 0.79
  },
  "detected_format": null
}
```

## Development Workflow

### Adding New Features
1. Create a new branch: `git checkout -b feature/your-feature-name`
2. Write tests for your new functionality (maintain 90%+ coverage)
3. Implement the feature
4. Run tests: `cargo test`
5. Update documentation as needed
6. Commit and submit a pull request

### Running Code Quality Checks
```bash
# Install clippy if not already installed
rustup component add clippy

# Run clippy for lint checks
cargo clippy --all-targets --all-features

# Run formatter
cargo fmt
```

## CI/CD Workflows

The project includes GitHub Actions workflows:
- `test.yml`: Runs on PRs and pushes to main, executes all tests
- `coverage.yml`: Verifies code coverage stays above 90%
- `release.yml`: Builds release artifacts when tags are pushed

## Troubleshooting

### Common Issues

**Issue**: "error: toolchain 'stable' is not installed"
**Solution**: Run `rustup toolchain install stable`

**Issue**: "command not found: cargo"
**Solution**: Install Rust using the official installer: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

**Issue**: Build fails with dependency errors
**Solution**: Run `cargo clean` and then `cargo build` again

**Issue**: Test coverage below 90%
**Solution**: Add more comprehensive tests to increase coverage