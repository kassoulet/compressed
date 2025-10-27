# CLI Contract: File Compression Checker

## Overview

This document specifies the command-line interface contract for the compressible tool, defining the expected behavior, inputs, outputs, and error conditions.

## Command Format

```
compressible [OPTIONS] <FILE_PATH>
```

## Arguments

### Positional Arguments

**FILE_PATH** (required)
- Type: String
- Description: Path to the file to analyze for compressibility
- Validation: Must be a valid file path that exists and is readable
- Example: `/path/to/file.txt`, `./data/large_file.bin`

## Options

**-d, --detect-compression**
- Type: Flag (boolean)
- Description: Enable detection of known compression formats (gzip, zip, bz2, xz)
- Default: false
- Behavior: When enabled, the tool will check for compression signatures in the file

**-j, --json**
- Type: Flag (boolean)  
- Description: Output results in JSON format instead of human-readable text
- Default: false
- Behavior: When enabled, output follows JSON schema defined below

**-h, --help**
- Type: Flag
- Description: Display help information
- Behavior: Print usage information and exit with code 0

**-V, --version** 
- Type: Flag
- Description: Display version information
- Behavior: Print version information and exit with code 0

## Output Formats

### Human-Readable Format (default)

The tool outputs analysis results in a single-line format:
```
{file_path}: Compressibility={percentage}%, Entropy={value} bits/byte, Format={format_name|None}, Time={seconds}s
```

During analysis, progress is shown on a single line that updates in place:
```
{file_path} [Progress: {percentage}% - {processed}/{total}MB @ {speed}MB/s - ETA {time}] [Complete in {total_time}s]
```

### JSON Format (with --json flag)

The tool outputs analysis results as a JSON object:

```json
{
  "file_path": "string",
  "analysis_method": "sampling|full_file",
  "compression_score": "float (0.0-100.0)",
  "entropy": "float (0.0-8.0)",
  "compression_levels": {
    "min": "float (0.0-1.0)",
    "mid": "float (0.0-1.0)", 
    "max": "float (0.0-1.0)"
  },
  "detected_format": "string|null",
  "sample_size": "integer",
  "processing_time_ms": "integer"
}
```

## Exit Codes

- `0`: Success - File analyzed successfully
- `1`: General error - Problem during analysis (e.g., algorithm failure)
- `2`: Usage error - Invalid command-line arguments
- `3`: File error - File doesn't exist, not readable, or I/O error

## Error Output

Error messages are written to stderr in human-readable format:

```
Error: {descriptive error message}
```

For example:
- `Error: File does not exist: /nonexistent/file.txt`
- `Error: Permission denied: /restricted/file.bin`
- `Error: File too small for meaningful analysis: sample.txt`

## Behavioral Specifications

### File Sampling Behavior
- For files ≥ 10MB: Sample 10 random 1MB blocks
- For files < 10MB: Analyze the entire file
- Blocks are selected randomly to avoid bias
- Blocks do not overlap

### Compression Score Calculation
- Calculated as: (1 - compressed_size / original_size) * 100
- Uses zstd compression at maximum level by default
- Higher score indicates higher compressibility

### Entropy Calculation
- Calculated using Shannon entropy formula
- Based on byte frequency distribution
- Range: 0.0 (completely predictable) to 8.0 (completely random)

### Format Detection
- Only active when --detect-compression flag is used
- Checks for magic bytes at file start
- Supports: gzip, zip, bz2, xz formats
- Returns "null" or "None" if no format detected

## Performance Guarantees

### Time Complexity
- Analysis completes within 10 seconds for files up to 1GB
- Processing time scales approximately linearly with sample size, not total file size

### Memory Usage
- Memory usage remains under 200MB regardless of input file size
- Achieved through sampling approach and efficient data structures

## Examples

### Successful Analysis
```bash
$ compressible sample.txt
sample.txt: Compressibility=78.3%, Entropy=4.2 bits/byte, Format=None, Time=2.5s
```

### With Progress Display
```bash
$ compressible large_file.bin
large_file.bin [Progress: 45% - 4.5/10MB @ 2.1MB/s - ETA 2.6s] [Complete in 5.2s]
large_file.bin: Compressibility=62.1%, Entropy=5.1 bits/byte, Format=None, Time=5.2s
```

### JSON Output
```bash
$ compressible sample.txt --json
{
  "file_path": "sample.txt",
  "analysis_method": "sampling",
  "compression_score": 78.3,
  "entropy": 4.2,
  "compression_levels": {
    "min": 0.85,
    "mid": 0.79,
    "max": 0.76
  },
  "detected_format": null,
  "sample_size": 10485760,
  "processing_time_ms": 2500
}
```

### Error Case
```bash
$ compressible nonexistent.txt
Error: File does not exist: nonexistent.txt
```

## Testing and Quality Requirements

### Contract Testing
- All CLI interface behaviors must be validated with contract tests
- Output formats (both human-readable and JSON) must match the specified schema
- Exit codes must conform to the specified values
- Error messages must follow the specified format

### Test Coverage
- Minimum 90% code coverage required for all functionality
- All edge cases specified in this contract must be tested
- Performance requirements must be validated in tests

## CI/CD Integration

The CLI contract is validated automatically in the GitHub Actions workflow:
- Pull requests must pass all contract tests
- Code coverage must remain above 90%
- All tests must pass before merging

## Modern CLI Interface Requirements

The tool implements a clean, modern console-based interface following Ruff best practices:

### Interface Design
- Console-based with no panels or complex UI elements
- Clean, readable output formatting
- Consistent visual design across all output modes

### Progress and Results Display
- **Progress Indicators**: Single-line display that updates in place during analysis
- **Results Display**: Final results shown on a single line after analysis completes
- **User Experience**: Responsive interface with quick feedback for small files
- **Long Operations**: Progress indicators for analysis of large files
- **Clear Communication**: Actionable error messages

### Standards Compliance
- Follows Unix conventions: args → stdout, errors → stderr
- Proper exit codes (0=success, non-zero=errors)
- Supports both short and long-form options
- Comprehensive help system with usage examples

### Output Formats
- Human-readable format for console consumption (single-line results)
- JSON format for programmatic usage
- Consistent field naming and structure across formats