# Specifications for Compressed Tool

This directory contains the feature specifications for the compressed tool, a Rust-based command-line utility that analyzes files to determine their compressibility.

## Overview

The compressed tool is designed to:
- Analyze files to determine compressibility by sampling a single 4KB block from the middle of the file
- Calculate entropy to measure randomness in file content
- Test compression using zstd with only the middle level (level 6)
- Provide compression score as a percentage
- Optionally detect known compression algorithms (gzip, zip, bz2, xz)
- Optimize for speed by sampling instead of reading entire files
- Ensure memory usage stays under 200MB and analysis completes within 10 seconds
- Provide color-coded output (green for compressed files, red for compressible files)
- Format output as: {marker} {entropy} {compressibility} {filename} {detected format}

## Available Specifications

### 001-file-compression-check-with-zstd
- **Feature**: File compression checker with zstd
- **Status**: Implemented
- **Description**: Core functionality for checking file compressibility using zstd compression at middle level (6). Includes entropy calculation, compression algorithm detection, and color-coded output formatting. Implementation simplified from original spec to use single 4KB sample from middle of file.

### 001-file-compressibility-check
- **Feature**: File compressibility assessment
- **Status**: Planned
- **Description**: Additional functionality for deeper analysis of file compressibility characteristics.

## Directory Structure

Each specification follows a consistent structure:

```
specs/
├── feature-number-feature-name/
│   ├── spec.md          # Detailed feature specification
│   ├── plan.md          # Implementation plan
│   ├── tasks.md         # Specific implementation tasks
│   ├── research.md      # Research notes and findings
│   ├── data-model.md    # Data models and structures
│   ├── quickstart.md    # Quickstart guide
│   └── checklists/      # Implementation checklists
└── README.md           # This file
```

## Development Guidelines

- Each feature specification includes user stories, requirements, success criteria, and testing requirements
- Specifications follow a consistent format with mandatory sections for requirements and testing
- Implementation follows library-first design with CLI wrapper
- Code must maintain 90%+ test coverage
- Performance requirements include maximum 10 seconds execution time and 200MB memory usage

## Implementation Status

The core functionality as specified in `001-file-compression-check-with-zstd` has been implemented according to the specifications.