# Feature Specification: File Compression Checker (Corrected Implementation)

**Feature Branch**: `001-file-compression-check-with-zstd`  
**Created**: Friday, October 24, 2025  
**Status**: Implemented  
**Input**: User description: "Create a tool that read a file, check if it is compressible. Calculate the file's entropy if possible. Also check if the file contains a known compression algo (This should be optionnal). We should optimize for speed, for example sample ten 1M blocs for the file instead of reading all the content. The \"compressible\" check consists compression using zstd with three levels (min/mid/max)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Check File Compressibility (Priority: P1)

A user wants to quickly determine if one or more files are compressible. The user runs the tool with one or more file paths as input and receives an assessment of whether each file can be significantly compressed using compression level 6 (middle level).

**Why this priority**: This is the core functionality that provides immediate value by helping users make decisions about file storage, archiving, and transmission.

**Independent Test**: Can be fully tested by running the tool on various file types and verifying the compressibility assessment is provided within the expected time limits.

**Acceptance Scenarios**:

1. **Given** a user has one or more files to analyze, **When** they run the command with the file paths, **Then** the tool returns whether each file is compressible with compression level 6 assessment
2. **Given** a user provides an invalid file path, **When** they run the command, **Then** the tool returns an appropriate error message
3. **Given** a user has a large file, **When** they run the command, **Then** the tool returns results quickly using optimized sampling approach
4. **Given** a user provides multiple file paths, **When** they run the command, **Then** the tool returns results for each file individually with file identification

---

### User Story 2 - Calculate File Entropy (Priority: P1)

A user wants to understand the randomness/complexity of one or more files' content. The user runs the tool and receives an entropy value for each file that indicates how much the file can be compressed.

**Why this priority**: Entropy calculation provides a quantitative measure of compressibility, which is essential for predicting compression ratios and understanding file structure.

**Independent Test**: Can be tested by calculating entropy on files with known characteristics and verifying the values are within expected ranges.

**Acceptance Scenarios**:

1. **Given** a user has a file to analyze, **When** they run the command requesting entropy, **Then** the tool returns an entropy value between 0 and 8 bits per byte
2. **Given** a file with highly repetitive content, **When** entropy is calculated, **Then** the result should be a low value indicating high compressibility
3. **Given** a file with random content, **When** entropy is calculated, **Then** the result should be close to 8 bits per byte indicating low compressibility
4. **Given** a user has multiple files to analyze, **When** they run the command, **Then** the tool returns entropy values for each file individually

---

### User Story 3 - Detect Known Compression Algorithms (Priority: P2)

A user wants to identify if one or more files have already been compressed with known compression algorithms. The tool optionally scans each file for signatures of common compression formats.

**Why this priority**: This prevents users from needlessly re-compressing already compressed files, which could be counterproductive or result in larger files.

**Independent Test**: Can be tested by providing files compressed with different algorithms (gzip, zip, etc.) and verifying the tool correctly identifies them.

**Acceptance Scenarios**:

1. **Given** a user has a compressed file, **When** they run the command with compression detection enabled, **Then** the tool identifies the compression algorithm used
2. **Given** a user has an uncompressed file, **When** they run the command with compression detection enabled, **Then** the tool reports no known compression is detected
3. **Given** a user runs the tool without enabling compression detection, **When** the command executes, **Then** the tool skips this analysis step
4. **Given** a user has multiple files with different compression formats, **When** they run the command with compression detection enabled, **Then** the tool identifies the compression algorithm for each file

---

### Edge Cases

- What happens when the file is empty or has only a single byte? → Handled by entropy calculation which returns 0.0 for empty data
- How does the system handle files with insufficient data for meaningful sampling? → The tool samples a 4KB block from the middle of the file, or the entire file if smaller
- What happens when the file is corrupted or unreadable? → Appropriate error message is returned
- How does the system handle extremely large files (gigabytes in size)? → Processing remains fast as only a 4KB block is sampled regardless of file size
- What happens when the file contains mixed content types (some compressible, some not)? → The tool analyzes the sampled 4KB block and provides an overall assessment
- What happens when the user provides multiple files to analyze? → Process each file sequentially and display results for each on a separate line

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Tool MUST read one or more files from provided paths
- **FR-002**: Tool MUST analyze file compressibility by sampling a single 4KB block from the middle of the file to optimize for speed
- **FR-003**: Tool MUST analyze exactly 1 single 4KB block from the middle of each file (not random sampling)
- **FR-004**: Tool MUST calculate and return the entropy of the sampled data
- **FR-005**: Tool MUST determine if the file is likely compressible based on compression testing with level 6 only (middle level of zstd)
- **FR-006**: Tool MUST provide an optional feature to detect known compression algorithms
- **FR-007**: Tool MUST run efficiently and complete analysis within 10 seconds
- **FR-008**: Tool MUST return clear results indicating compressibility assessment and entropy value
- **FR-009**: Tool MUST perform compression test at level 6 only (simplified from original spec of 3 levels)
- **FR-100**: Tool MUST return results in a specific format: `{marker} {entropy} {compressibility} {filename} {detected format}` where marker is ✓ for already compressed (ratio >= 0.9) or - for compressible (ratio < 0.9)
- **FR-011**: Tool MUST detect and identify the following compression formats: gzip, zip, bz2, xz
- **FR-012**: Tool MUST return a clear error message with the specific reason when a file cannot be read due to permissions, corruption, or other issues
- **FR-013**: If a file is smaller than 4KB, Tool MUST analyze the entire file instead of using the sampling approach
- **FR-014**: Tool MUST return a compression score (e.g. 80%) instead of a simple compressible/not-compressible classification
- **FR-015**: Tool MUST accept multiple file paths as command line arguments and process each file individually
- **FR-016**: Tool MUST display the result for each file on its own single line when using text format
- **FR-017**: Tool MUST format entropy to one decimal place (x.y format)
- **FR-018**: Tool MUST format compressibility as percentage right-aligned in 3 characters (e.g. " 99%", "  2%")
- **FR-019**: Tool MUST use green color for compressed files (marker, entropy, and score in green) and red for status of compressible files (with normal numbers)
- **FR-020**: Tool MUST NOT show file sizes in the output (this was removed from original spec)

### Key Entities

- **File Sample**: A 4KB block extracted from the middle of the target file for analysis
- **Entropy Value**: A numerical measure (0-8 bits per byte) of the randomness in the sampled data
- **Compressibility Assessment**: A determination of whether the file can be significantly compressed
- **Compression Level**: Single compression level (6) used to determine compressibility
- **Compression Algorithm Signature**: Specific byte patterns that identify known compression formats
- **Compression Score**: A percentage indicating the expected compression ratio
- **File Analysis Result**: A complete set of results for a single file including path, entropy, ratio and format detection

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Analysis completes within 10 seconds for files of any size, with consistently fast performance due to 4KB sampling approach
- **SC-002**: Tool correctly identifies highly compressible files with high accuracy when tested against various file types
- **SC-003**: Entropy values are calculated and returned for 100% of analyzed files
- **SC-004**: Users can determine file compressibility with compression level 6 in a single command execution
- **SC-005**: Memory usage remains under 200MB regardless of input file size due to 4KB sampling approach
- **SC-006**: Each file analysis result is displayed on its own single line allowing for easy parsing when multiple files are processed
- **SC-007**: Processing multiple files in one command is as performant as single file processing on a per-file basis
- **SC-008**: Output format follows `{marker} {entropy} {compressibility} {filename} {detected format}` with proper formatting and coloring

## Additional Requirements

### Testing Requirements

- **TR-001**: All functionality MUST be covered by unit tests with minimum 90% code coverage
- **TR-002**: Unit tests MUST verify entropy calculation accuracy with known input data
- **TR-003**: Unit tests MUST verify compression detection with sample files of known formats
- **TR-004**: Unit tests MUST verify correct error handling for unreadable files
- **TR-005**: Integration tests MUST verify the complete analysis workflow
- **TR-006**: Integration tests MUST verify multiple file processing works correctly
- **TR-007**: Integration tests MUST verify single-line output format for each file

### CI/CD Requirements

- **CI-001**: GitHub Actions workflow MUST run all unit tests on every pull request
- **CI-002**: GitHub Actions workflow MUST run integration tests on every push to main branch
- **CI-003**: GitHub Actions workflow MUST verify code coverage stays above 90%
- **CI-004**: GitHub Actions workflow MUST run linting and formatting checks
- **CI-005**: Build workflow MUST create release artifacts for multiple platforms
- **CI-006**: GitHub Actions workflow MUST NOT attempt to upload to Codecov due to rate limit issues

### CLI Interface Requirements

- **CLI-001**: The tool MUST have a clean, modern console-based CLI interface (no panels or complex UI elements)
- **CLI-002**: The CLI MUST follow Rust CLI best practices for command-line applications
- **CLI-003**: The interface MUST be intuitive with clear help text and examples
- **CLI-004**: The tool MUST support both short and long-form options (e.g., `-d` and `--detect-compression`)
- **CLI-005**: The CLI MUST provide appropriate exit codes (0 for success, non-zero for errors)
- **CLI-006**: The interface MUST be responsive without progress indicators (progress bar was removed)
- **CLI-007**: The CLI MUST follow standard Unix conventions for input/output streams
- **CLI-008**: The CLI MUST accept multiple file paths as arguments
- **CLI-009**: The tool MUST format output with appropriate coloring (green for compressed files, red for compressible status)
- **CLI-010**: The tool MUST display output in the format: `{marker} {entropy} {compressibility} {filename} {detected format}`

## Clarifications

### Session 2025-10-24

- Q: In what format should the tool present results to the user? → A: `{marker} {entropy} {compressibility} {filename} {detected format}` with colored output
- Q: Which file formats and compression algorithms should the tool specifically recognize? → A: Common formats only (gzip, zip, bz2, xz)
- Q: How should the tool respond when it encounters a file that cannot be read due to permissions, corruption, or other issues? → A: Return a clear error message with the specific reason for failure
- Q: What is the minimum file size required for the tool to provide accurate analysis, and how should it handle files smaller than this threshold? → A: Tool samples 4KB block from middle, or entire file if smaller
- Q: What percentage reduction in file size should be considered as \"compressible\"? → A: Provide a compression score (eg. 80%), files with ratio >= 0.9 are considered already compressed
- Q: How should the tool behave when analyzing a file with mixed content types (some compressible, some not)? → A: Analyze the sampled 4KB block and provide an overall compression score
- Q: What specific zstd compression level values should be used? → A: Only level 6 (middle level) for performance
- Q: What are the performance expectations for files of different sizes, and how should performance scale? → A: Fixed time regardless of file size due to 4KB sampling approach
- Q: What precision should be used for the numerical values in the output (entropy, compression ratios, etc.)? → A: 1 decimal place for entropy, percentage for compression
- Q: Can the tool process multiple files in a single command? → A: Yes, the tool should accept multiple file paths as arguments
- Q: How should the output be formatted when processing multiple files? → A: Each file's result should appear on its own single line for easy parsing
- Q: How has the implementation changed from the original spec? → A: Implementation simplified to sample only 1 single 4KB block from middle of file instead of 10 random 1MB blocks; only uses middle compression level 6 instead of 3 levels; removed progress bar; uses different color scheme; uses checkmark (✓) vs dash (-) for status indication