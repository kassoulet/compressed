# Coverage Commands

## Installing cargo-tarpaulin
```bash
cargo install cargo-tarpaulin
```

## Running Tests
```bash
# Run all tests to ensure they pass
cargo test

# Run tests with verbose output
cargo test --verbose
```

## Running Coverage Analysis
```bash
# Run coverage analysis with XML output
cargo tarpaulin --verbose --workspace --out Xml

# Run coverage analysis with HTML output
cargo tarpaulin --verbose --workspace --out Html

# Run coverage analysis with both XML and HTML output
cargo tarpaulin --verbose --workspace --out Xml --out Html
```

## Interpreting Results
The coverage report will show:
- Overall coverage percentage
- Lines covered vs total lines
- Uncovered lines by file
- Change in coverage from previous runs

## Current Status
As of the latest run:
- **Coverage**: 91.55%
- **Lines Covered**: 130/142
- **Uncovered Lines**: 12 lines (mostly in src/main.rs and src/lib.rs)

## Maintaining Coverage
To maintain or improve coverage:
1. Run tests regularly: `cargo test`
2. Check coverage: `cargo tarpaulin --verbose --workspace --out Xml`
3. Add tests for any new uncovered lines
4. Focus especially on src/main.rs and src/lib.rs for further improvements
