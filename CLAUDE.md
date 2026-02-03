# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Desktop-cleaner is a Rust CLI tool that finds and removes duplicate screenshots from macOS Desktop directories. It scans for `Screenshot*.png` files, computes SHA1 hashes to identify duplicates, displays them in an interactive terminal UI with image previews, and generates a bash cleanup script.

## Build and Test Commands

```bash
cargo build                  # Debug build
cargo build --release        # Release build
cargo test                   # Run all tests (17 tests)
cargo test <test_name>       # Run a single test
cargo clippy                 # Lint checks
cargo check                  # Fast compilation check
```

Run the application:
```bash
./target/release/desktop-cleaner              # Uses ~/Desktop
./target/release/desktop-cleaner --desktop /path/to/dir
```

## Architecture

The application follows a pipeline architecture:

```
CLI Args → Scanner → Hasher → UI → Script Generator
```

**Module responsibilities:**

- `main.rs` - CLI argument parsing (clap), path resolution, orchestration
- `scanner.rs` - Glob-based file discovery for `Screenshot*.png` patterns
- `hasher.rs` - SHA1 hash computation and duplicate grouping via HashMap
- `ui.rs` - Terminal UI (ratatui + crossterm) with image rendering (ratatui-image)
- `script.rs` - Bash script generation with shell-safe path escaping

**Key dependencies:** anyhow (errors), clap (CLI), ratatui/crossterm (TUI), image/ratatui-image (images), sha1 (hashing), tempfile (script output)

## UI Key Bindings

- `Y` - Delete all files in current duplicate group
- `N` - Skip current group
- `C` or `Esc` - Cancel and exit

## Testing Approach

Tests use `tempfile::TempDir` for transient filesystem operations. Each module has focused unit tests for its core functionality.
