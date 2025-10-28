# compressed Development Guidelines

Auto-generated from all feature plans. Last updated: 2025-10-28

## Active Technologies
- Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities, clap for CLI parsing (001-file-compression-check-with-zstd)
- N/A (command-line tool, no persistent storage needed) (001-file-compression-check-with-zstd)
- Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities, clap for CLI parsing, console utilities for modern interface (001-file-compression-check-with-zstd)

- Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities (001-file-compression-check-with-zstd)

## Project Structure

```text
src/
tests/
```

## Commands

cargo test cargo clippy cargo tarpaulin

## Code Style

Rust 1.75 or later: Follow standard conventions

## Recent Changes
- 001-file-compression-check-with-zstd: Added Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities, clap for CLI parsing, console utilities for modern interface, indicatif for progress indicators
- 001-file-compression-check-with-zstd: Added Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities, clap for CLI parsing

- 001-file-compression-check-with-zstd: Added Rust 1.75 or later + zstd compression library, entropy calculation library, file I/O utilities
- Updated color scheme: green for compressed files (status, entropy, and score), red only for status of compressible files with normal numbers
- Removed size display from output
- Corrected logic: checkmark (✓) indicates file is already compressed (compression ratio >= 0.9)
- Renamed tool from "compressible" to "compressed"
- Removed progress bar functionality
- Achieved 91.55% code coverage (exceeding 90% requirement)
- Added comprehensive unit and integration tests (41 total tests)
- Added documentation updates with coverage information

<!-- MANUAL ADDITIONS START -->
## Manual Additions

### Core Functionality
- File Analysis: Samples 1 single 4KB block from the middle of the file (instead of 10 random 1MB blocks)
- Compression Testing: Uses only the middle compression level (6) with zstd (instead of 3 levels)
- Multiple File Support: The tool accepts multiple file arguments and processes each file separately, outputting one line per file
- Output Format: Single line display with format: `{compressed} {entropy} {compressability} {filename} {detected format}`
- Color Coding: Shows compressed file status in green with green numbers, and compressible file status in red with normal numbers
- Percentage Alignment: Compressibility percentage right-aligned in 3 characters for consistent formatting

### Technical Details
- Technology Stack: Rust 1.75+ with zstd compression library, clap for CLI parsing, indicatif for progress indicators
- Architecture: Library-first design with CLI wrapper, organized into analyzer, detector, and utils modules
- Output Field Details:
  - compressed: check-mark (✓) if file is already compressed (compression ratio >= 0.9) or dash (-) if compressible (compression ratio < 0.9), with colors (green for compressed status, red for compressible status)
  - entropy: formatted to one decimal place (x.y format, e.g., 3.9), with colors (green for compressed files, normal for compressible files)
  - compressability: compression ratio as percentage (xx% format, right-aligned in 3 chars, e.g., " 99%", "  2%"), with colors (green for compressed files, normal for compressible files)
  - filename: the name of the file being analyzed, without color
  - detected format: detected compression format or empty string if no format is detected, without color
- Performance: Maximum 10 seconds execution time regardless of file size, memory usage under 200MB
- Testing: Minimum 90% code coverage with unit, integration, and contract tests

<!-- MANUAL ADDITIONS END -->
