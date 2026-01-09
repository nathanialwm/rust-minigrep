# rust-minigrep

A command-line text search tool built in Rust, inspired by the classic `grep` utility. This project demonstrates core Rust concepts including ownership, lifetimes, error handling, and module organization.

## Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Project Structure](#project-structure)
- [Testing](#testing)
- [Key Rust Concepts](#key-rust-concepts)
- [Environment Variables](#environment-variables)
- [License](#license)

## Features

- **Text Search**: Search for patterns in text files
- **Case-Insensitive Mode**: Toggle case sensitivity via environment variable
- **Detailed Results**: Shows line numbers and exact position of matches
- **Error Handling**: Robust error handling using Rust's `Result` type
- **Zero-Copy Performance**: Uses string slices for efficient memory usage

## Installation

Ensure you have Rust installed. If not, get it from [rustup.rs](https://rustup.rs/).

Clone and build the project:
```bash
git clone <your-repo-url>
cd rust-minigrep
cargo build --release
```

## Usage

### Basic Search
```bash
cargo run <query> <file_path>
```

Example:
```bash
cargo run "three" poem.txt
```

### Case-Insensitive Search
Set the `IGNORE_CASE` environment variable:

**Windows (PowerShell):**
```powershell
$env:IGNORE_CASE=1; cargo run "rust" poem.txt
```

**Unix/Linux/macOS:**
```bash
IGNORE_CASE=1 cargo run "rust" poem.txt
```

### Output Format
```
Searching for 'three' in file 'poem.txt'
word position: 0, line number: 2: three flowers for the bee
word position: 5, line number: 4: Pick three.
```

## Project Structure

```
rust-minigrep/
├── src/
│   ├── main.rs       # Entry point, argument parsing, error handling
│   ├── lib.rs        # Library code, search logic
│   └── config.rs     # Configuration struct and parsing
├── tests/
│   └── search_test.rs  # Integration tests
├── Cargo.toml        # Project manifest
└── README.md
```

### Module Organization
- **main.rs**: Binary crate - handles CLI interaction and program flow
- **lib.rs**: Library crate - contains reusable search logic and `Line` struct
- **config.rs**: Configuration management with environment variable support

## Testing

Run all tests:
```bash
cargo test
```

Run specific test:
```bash
cargo test test_search_simple
```

Run tests with output:
```bash
cargo test -- --nocapture
```

### Test Coverage
- Simple search functionality
- Complex multi-match scenarios
- Case-insensitive search
- Punctuation and special character handling

## Key Rust Concepts

This project demonstrates several important Rust concepts:

### Lifetimes
```rust
pub struct Line<'a> {
    pub text: &'a str,  // Lifetime annotation
    pub number: usize,
    pub query_at: usize,
}
```
The `'a` lifetime ensures string slices in `Line` don't outlive the original text.

### Ownership & Borrowing
- References (`&`) allow borrowing without taking ownership
- Zero-copy design: results reference original file contents

### Error Handling
- `Result<T, E>` type for recoverable errors
- `?` operator for error propagation
- Custom error messages with context

### Iterator Patterns
```rust
contents
    .lines()
    .enumerate()
    .filter_map(|(index, line)| { ... })
    .collect()
```
Functional programming style with zero-cost abstractions.

### Closures
```rust
.filter_map(|(index, line)| {
    if line.contains(query) { Some(...) } else { None }
})
```
Anonymous functions that capture environment variables.

## Environment Variables

| Variable | Effect |
|----------|--------|
| `IGNORE_CASE` | When set, enables case-insensitive searching |

Example:
```bash
IGNORE_CASE=1 cargo run "RUST" poem.txt  # Matches "rust", "Rust", "RUST", etc.
```

## License

Unlicensed

## Learning Resources

This project is based on Chapter 12 of [The Rust Programming Language](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) book.

---

**Built with Rust** 🦀
