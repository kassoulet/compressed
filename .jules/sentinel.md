## 2026-02-07 - [FIFO Blocking Denial of Service]
**Vulnerability:** The application would block indefinitely when attempting to open or read from a named pipe (FIFO) provided as a command-line argument.
**Learning:** Rust's `File::open` on a FIFO blocks until there is a writer. CLI tools that process user-provided paths should validate that the target is a regular file to avoid such hangs.
**Prevention:** Use `std::fs::metadata(path)?.is_file()` before opening files, or use non-blocking IO if special files must be supported.
