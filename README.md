# Mini-Grep

A fast, parallel command-line text and regex search tool written in Rust, inspired by `ripgrep`.

**Mini-Grep** traverses directories while respecting `.gitignore` rules, searches files in parallel across all available CPU cores using `rayon` work-stealing, and prints color-highlighted matches with exact line and column numbers.

## Features

- **Parallel Search (`rayon`):** Distributes file processing across CPU cores safely with zero data races (`Send` + `Sync`).
- **Automata-Based Regex Engine (`regex`):** Compiles the pattern once and shares the immutable `&Regex` reference across threads.
- **`.gitignore`-Aware Traversal (`ignore`):** Automatically skips `.git/`, `target/`, `node_modules/`, and ignored files.
- **Colorized Terminal Output (`colored`):** Highlights file paths, line/column numbers, and all matches on each line (with Windows virtual terminal ANSI support).
- **Benchmark Mode (`--single`):** Allows direct comparison between single-threaded and parallel execution using monotonic timing (`std::time::Instant`).
- **Case-Insensitive Matching (`-i` / `--ignore-case`):** Optional case-insensitive regex compilation.

## Installation

Make sure you have [Rust & Cargo](https://rustup.rs/) installed:

```bash
git clone [https://github.com/C-Cdev/minigrep.git](https://github.com/C-Cdev/minigrep.git)
cd minigrep
cargo build --release