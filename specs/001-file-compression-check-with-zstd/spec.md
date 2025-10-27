# Feature Specification: File Compression Checker

**Feature Branch**: `001-file-compression-check-with-zstd`  
**Created**: Friday, October 24, 2025  
**Status**: Implemented  
**Input**: User description: "Create a tool that read a file, check if it is compressible. Calculate the file's entropy if possible. Also check if the file contains a known compression algo (This should be optionnal). We should optimize for speed, for example sample ten 1M blocs for the file instead of reading all the content. The \"compressible\" check consists compression using zstd with three levels (min/mid/max)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Check File Compressibility (Priority: P1)

A user wants to quickly determine if one or more files are compressible. The user runs the tool with one or more file paths as input and receives an assessment of whether each file can be significantly compressed using multiple compression levels (min/mid/max).

**Why this priority**: This is the core functionality that provides immediate value by helping users make decisions about file storage, archiving, and transmission.

**Independent Test**: Can be fully tested by running the tool on various file types and verifying the compressibility assessment is provided within the expected time limits.

**Acceptance Scenarios**:

1. **Given** a user has one or more files to analyze, **When** they run the command with the file paths, **Then** the tool returns whether each file is compressible with multiple compression level assessments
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

- What happens when the file is empty or has only a single byte?
- How does the system handle files with insufficient data for meaningful sampling (less than 10MB)? → If file is smaller than 10MB, analyze the entire file instead of sampling
- What happens when the file is corrupted or unreadable?
- How does the system handle extremely large files (gigabytes in size)? → Fixed 10s max regardless of file size over 1GB
- What happens when the file contains mixed content types (some compressible, some not)? → The tool analyzes mixed content as a whole and provides an overall compression score
- What happens when the user provides multiple files to analyze? → Process each file sequentially and display results for each on a separate line

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Tool MUST read one or more files from provided paths
- **FR-002**: Tool MUST analyze file compressible by sampling 1MB blocks to optimize for speed
- **FR-003**: Tool MUST analyze exactly 10 randomly selected 1MB blocks from each file
- **FR-004**: Tool MUST calculate and return the entropy of the sampled data if possible
- **FR-005**: Tool MUST determine if the file is likely compressible based on compression testing with three levels: min=1, mid=6, max=19 (zstd's default scale)
- **FR-006**: Tool MUST provide an optional feature to detect known compression algorithms
- **FR-007**: Tool MUST run efficiently and complete analysis within a reasonable time frame (seconds, not minutes)
- **FR-008**: Tool MUST return clear results indicating compressibility assessment and entropy value
- **FR-009**: Tool MUST perform compression tests at minimum (level 1), medium (level 6), and maximum (level 19) compression levels to determine compressibility
- **FR-010**: Tool MUST return results in a human-readable text format with labeled values on a single line per file, using 1 decimal place for all numerical values
- **FR-011**: Tool MUST detect and identify the following compression formats: gzip, zip, bz2, xz
- **FR-012**: Tool MUST return a clear error message with the specific reason when a file cannot be read due to permissions, corruption, or other issues
- **FR-013**: If a file is smaller than 10MB, Tool MUST analyze the entire file instead of using the sampling approach
- **FR-014**: Tool MUST return a compression score (e.g. 80%) instead of a simple compressible/not-compressible classification
- **FR-015**: Tool MUST accept multiple file paths as command line arguments and process each file individually
- **FR-016**: Tool MUST display the result for each file on its own single line when using text format

### Key Entities

- **File Sample**: A 1MB block extracted from the target file for analysis
- **Entropy Value**: A numerical measure (0-8 bits per byte) of the randomness in the sampled data
- **Compressibility Assessment**: A determination of whether the file can be significantly compressed
- **Compression Levels**: Three compression levels (min=1, mid=6, max=19 per zstd's default scale) used to determine compressibility
- **Compression Algorithm Signature**: Specific byte patterns that identify known compression formats
- **Compression Score**: A percentage indicating the expected compression ratio
- **File Analysis Result**: A complete set of results for a single file including path, entropy, ratios and format detection

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Analysis completes within 10 seconds for files up to 1GB in size, with a maximum of 10 seconds regardless of input file size over 1GB
- **SC-002**: Tool correctly identifies highly compressible files with 90% accuracy when tested against a standard benchmark set
- **SC-003**: Entropy values are calculated and returned for 100% of analyzed files
- **SC-004**: Users can determine file compressibility with multiple compression levels in a single command execution
- **SC-005**: Memory usage remains under 200MB regardless of input file size due to sampling approach
- **SC-006**: Each file analysis result is displayed on its own single line allowing for easy parsing when multiple files are processed
- **SC-007**: Processing multiple files in one command is as performant as single file processing on a per-file basis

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

### CLI Interface Requirements

- **CLI-001**: The tool MUST have a clean, modern console-based CLI interface (no panels or complex UI elements)
- **CLI-002**: The CLI MUST follow Ruff best practices for command-line applications
- **CLI-003**: The interface MUST be intuitive with clear help text and examples
- **CLI-004**: The tool MUST support both short and long-form options (e.g., `-d` and `--detect-compression`)
- **CLI-005**: The CLI MUST provide appropriate exit codes (0 for success, non-zero for errors)
- **CLI-006**: The interface MUST be responsive with progress indicators for all files with file size and speed indicators
- **CLI-008**: The tool MUST display current progress on a single line that updates in place during analysis
- **CLI-009**: The tool MUST display final results on a single line per file after analysis completes
- **CLI-007**: The CLI MUST follow standard Unix conventions for input/output streams
- **CLI-010**: The CLI MUST accept multiple file paths as arguments

## Clarifications

### Session 2025-10-24

- Q: In what format should the tool present results to the user? → A: Human-readable text with labeled values on a single line per file
- Q: Which file formats and compression algorithms should the tool specifically recognize? → A: Common formats only (gzip, zip, bz2, xz)
- Q: How should the tool respond when it encounters a file that cannot be read due to permissions, corruption, or other issues? → A: Return a clear error message with the specific reason for failure
- Q: What is the minimum file size required for the tool to provide accurate analysis, and how should it handle files smaller than this threshold? → A: If file is smaller than 10MB, analyze the entire file instead of sampling
- Q: What percentage reduction in file size should be considered as \"compressible\"? → A: Provide a compression score (eg. 80%)
- Q: At what file size or processing time should the tool start showing progress indicators, and what form should these indicators take? → A: Show progress for all files with file size and speed indicators
- Q: How should the tool behave when analyzing a file with mixed content types (some compressible, some not)? → A: Analyze mixed content as a whole and provide an overall compression score
- Q: What specific zstd compression level values should be used for min/mid/max? → A: Min=1, Mid=6, Max=19 (zstd's default scale)
- Q: What are the performance expectations for files of different sizes, and how should performance scale? → A: Fixed 10s max regardless of file size over 1GB
- Q: What precision should be used for the numerical values in the output (entropy, compression ratios, etc.)? → A: 1 decimal place for all values
- Q: Can the tool process multiple files in a single command? → A: Yes, the tool should accept multiple file paths as arguments
- Q: How should the output be formatted when processing multiple files? → A: Each file's result should appear on its own single line for easy parsing