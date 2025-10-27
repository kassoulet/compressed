# Implementation Plan: File Compression Checker

**Branch**: `001-file-compression-check-with-zstd` | **Date**: Friday, October 24, 2025 | **Spec**: [link to spec.md](file:///home/gautier/SynologyDrive/code/compressible/specs/001-file-compression-check-with-zstd/spec.md)
**Input**: Feature specification from `/specs/001-file-compression-check-with-zstd/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

This feature implements a command-line tool that reads a file and determines its compressibility by sampling 1MB blocks (or analyzing the entire file if smaller than 10MB). It calculates the file's entropy and provides a compression score using zstd compression at three levels (min=1, mid=6, max=19). The tool also optionally detects known compression formats (gzip, zip, bz2, xz) and returns results in human-readable text format with 1 decimal precision. The implementation includes a modern CLI interface that displays progress on a single line that updates in place and final results on a single line after analysis.

## Technical Context

**Language/Version**: Rust 1.75 or later  
**Primary Dependencies**: zstd compression library, entropy calculation library, file I/O utilities, clap for CLI parsing, console utilities for modern interface, indicatif for progress indicators  
**Storage**: N/A (command-line tool, no persistent storage needed)  
**Testing**: cargo test (Rust's built-in testing framework) with minimum 90% code coverage requirement  
**Target Platform**: Linux/macOS/Windows (cross-platform command-line tool)  
**Project Type**: Single command-line application  
**Performance Goals**: Analysis completes within 10 seconds for files up to 1GB in size, memory usage under 200MB  
**Constraints**: <10 seconds p95 response time for 1GB files, <200MB memory usage, CLI interface with human-readable text output, 90% test coverage, modern console-based interface following Ruff best practices  
**Scale/Scope**: Single-file analysis, command-line usage, no concurrent processing requirements

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Library-First**: The tool will be structured as a library with a CLI wrapper, allowing core functionality to be used independently
- **CLI Interface**: Tool will follow text in/out protocol: args → stdout, errors → stderr with both human-readable and structured output; will implement modern console-based interface following Ruff best practices for CLI applications
- **Test-First (NON-NEGOTIABLE)**: All functionality will be developed with TDD approach: tests written first, then implementation; minimum 90% code coverage required
- **Integration Testing**: Testing will include contract tests for the CLI interface, unit tests for individual components, and integration tests for file analysis functionality
- **Observability**: Tool will provide structured logging and proper error reporting as specified in the feature requirements

Status: All constitutional requirements can be met with the planned approach, including the test coverage requirement.

## Project Structure

### Documentation (this feature)

```text
specs/001-file-compression-check-with-zstd/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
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

**Structure Decision**: Single Rust project with library-first approach. Core functionality is in the analyzer module, with a CLI wrapper in main.rs. The code is organized into logical modules: analyzer for the core file analysis logic, detector for identifying compression algorithms, and utils for common operations. Includes GitHub Actions workflows for CI/CD.

## Development Processes

### Testing Strategy
- **Unit Tests**: Each module will have comprehensive unit tests covering all functions with edge cases
- **Integration Tests**: End-to-end tests ensuring the complete analysis workflow functions correctly
- **Contract Tests**: Specific tests validating the CLI interface contract
- **Coverage**: Maintain minimum 90% code coverage as required by specification
- **Test Data**: Include sample files with known entropy and compression characteristics

### Continuous Integration
- **Pull Request Checks**: All tests must pass before PRs can be merged
- **Linting**: Rust code must pass clippy and fmt checks
- **Coverage Verification**: Automated checks to ensure test coverage stays above 90%
- **Cross-Platform Testing**: Verify functionality on Linux, macOS, and Windows

### CLI Interface Design
- **Modern Console UI**: Clean, responsive interface following Ruff best practices
- **User Experience**: Intuitive command structure with helpful error messages and examples
- **Progress Indicators**: Single-line in-place updating progress display during analysis
- **Results Display**: Single-line results display after analysis completes
- **Standard Conventions**: Follow Unix CLI conventions for input/output streams

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

No constitutional violations identified. All requirements can be met with the planned implementation approach, including the 90% test coverage requirement.

## Re-evaluation After Design

After completing the design phase, all constitutional requirements remain satisfied:
- Library-first approach implemented with core logic in a library module with a CLI wrapper
- CLI interface follows text in/out protocol with both human-readable and structured (JSON) output
- Test-first approach will be followed with unit, integration, and contract tests with 90% coverage
- Integration testing will cover CLI interface and file analysis functionality
- Proper observability through structured output and error reporting is implemented
- GitHub Actions workflows ensure CI/CD requirements are met
