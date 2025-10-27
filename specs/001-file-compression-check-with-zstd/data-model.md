# Data Model: File Compression Checker

## Core Entities

### FileAnalysis
**Description**: The primary result of analyzing a file for compressibility
**Fields**:
- `file_path`: String - The path of the file that was analyzed
- `compression_score`: f64 - A percentage (0.0-100.0) indicating expected compression ratio
- `entropy`: f64 - The calculated entropy value (0.0-8.0 bits per byte)
- `compression_levels`: HashMap<String, f64> - Compression ratios for min/mid/max levels
- `detected_format`: Option<CompressionFormat> - The detected compression format, if any
- `sample_size`: usize - The number of bytes sampled (or full file size if <10MB)
- `analysis_method`: String - Either "sampling" or "full_file" depending on approach used
- `processing_time_ms`: u128 - Time taken to process the file in milliseconds
- `progress_callback`: Option<Box<dyn Fn(f64)>> - Optional callback for progress updates

### CompressionFormat
**Description**: Enum representing known compression formats that can be detected
**Variants**:
- `Gzip` - Gzip compressed format
- `Zip` - Zip archive format 
- `Bzip2` - Bzip2 compressed format
- `Xz` - XZ compressed format

### FileSample
**Description**: A sampled block from a file used for analysis
**Fields**:
- `offset`: u64 - The starting position of the sample in the file
- `data`: Vec<u8> - The actual bytes of the sample
- `size`: usize - The size of the sample in bytes

### CompressionResult
**Description**: Result of a compression operation at a specific level
**Fields**:
- `compression_level`: String - The level used ("min", "mid", "max")
- `original_size`: usize - Size of the input data
- `compressed_size`: usize - Size after compression
- `compression_ratio`: f64 - Ratio of compressed size to original size
- `compression_time_ms`: u128 - Time taken for compression

## Data Relationships

```
FileAnalysis 1-* FileSample
FileAnalysis 1-* CompressionResult
FileAnalysis 0-1 CompressionFormat
```

## Validation Rules

### FileAnalysis Validation
- `compression_score` must be between 0.0 and 100.0
- `entropy` must be between 0.0 and 8.0
- `sample_size` must be positive and not exceed file size
- `processing_time_ms` must be non-negative

### FileSample Validation
- `offset` must be within the bounds of the original file
- `size` must be positive and match actual data length
- `data` must not be empty

### CompressionResult Validation
- `compression_ratio` must be between 0.0 and 1.0
- `original_size` must be positive
- `compressed_size` must be positive and not exceed original size
- `compression_time_ms` must be non-negative

## State Transitions

The system follows a simple state model:
1. **Pending** - File analysis requested but not started
2. **Sampling** - File blocks are being extracted for analysis
3. **Processing** - Entropy and compression analysis in progress
4. **FormatDetection** - Checking for known compression formats
5. **Complete** - Analysis finished with results available
6. **Failed** - Analysis failed with error information

## Serialization Format

For the CLI output, the primary format will be human-readable text:
```
File: /path/to/file
Analysis Method: sampling
Compression Score: 78.3%
Entropy: 4.2 bits/byte
Compression Ratios: Min: 0.85, Mid: 0.79, Max: 0.76
Detected Format: None
Sample Size: 10485760 bytes
Processing Time: 2.34 seconds
```

For programmatic usage, JSON format will also be available:
```json
{
  "file_path": "/path/to/file",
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
  "processing_time_ms": 2340
}
```

## Test Data Requirements

### Entropy Test Cases
- Zero entropy: Completely repetitive data (e.g., all zeros)
- High entropy: Random data (接近8.0 bits/byte)
- Known entropy: Data with calculable entropy values for verification

### Compression Detection Test Cases
- Gzip format sample: File with gzip magic bytes
- Zip format sample: File with zip signatures
- Bzip2 format sample: File with bzip2 headers
- Xz format sample: File with xz headers
- Uncompressed sample: Clear text or uncompressible data

### Edge Case Tests
- Empty file handling
- Single byte file
- File exactly 10MB (boundary condition)
- Very large file (>1GB)
- Corrupted or unreadable file

### Performance Test Cases
- Small files (< 1KB)
- Medium files (1-10MB)
- Large files (100MB-1GB)
- Processing time measurements

## Testing Validation Rules

### Unit Test Coverage Requirements
- All public functions must have unit tests
- Boundary conditions must be tested
- Error handling paths must be verified
- Target: Minimum 90% code coverage

### Integration Test Requirements
- Full analysis workflow end-to-end
- CLI interface contract validation
- File I/O operations verification
- Memory usage within limits

## CLI Interface Specifications

### Console Output Formats
- **Standard Output**: Clean, formatted human-readable results
- **JSON Output**: Structured data for programmatic consumption
- **Error Output**: Clear, actionable error messages to stderr
- **Progress Indicators**: Single-line in-place updating for long-running operations (files > 100MB)

### Command Structure
- **Arguments**: One or more required positional arguments (file paths)
- **Options**: Both short and long-form options supported
- **Help System**: Comprehensive help with usage examples
- **Exit Codes**: 0 for success, 1 for general errors, 2 for usage errors, 3 for file errors

### User Experience Requirements
- Follow Ruff best practices for CLI applications
- Console-based interface (no panels or complex UI elements)
- Responsive and fast feedback
- Consistent with Unix CLI conventions
- Progress displayed on single line that updates in place
- Results displayed on single line per file after analysis completes