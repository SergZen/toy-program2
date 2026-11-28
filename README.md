# toy-program2 — mini-grep

`toy-program2` is the second-generation implementation of the small
`mini-grep` command-line utility. It searches a file line by line, prints each
matching line as `<line_number>: <highlighted_text>`, and wraps every match in
ANSI bold-red escape codes.

The project uses only the Rust standard library. There are no external crates.

---

## The Prompt

All coding agents were given the exact same prompt to ensure a fair comparison:

```text
Build `toy-program2`, an improved version of `toy-program` (a CLI line-search utility `mini-grep` in Rust), and write `README.md` documenting the changes from `toy-program` and why they were made.

### 1. Constraints & Tech Stack
- Pure Rust using only the standard library (`std`); no external crates.
- Total line count of `src/main.rs` (including `#[cfg(test)]`) MUST NOT exceed 200 lines.
- Use `std::env`, `std::fs::File`, `std::io::{self, BufRead, BufReader}`, and `std::process::ExitCode` (or clean `Result` handling).
- Never use `.unwrap()` or `panic!()` in runtime paths or error handling.
- Stream files line-by-line via `BufReader` and `lines()` (never `fs::read_to_string`).
- Include a `.gitignore` file in the project root ignoring build artifacts (`target/`), editor/OS files, etc.

### 2. Architecture & Modules (`src/main.rs`)
Structure `src/main.rs` cleanly into focused components:
1. `Config` and `parse_args(args)`:
   - Parses `<pattern> <file_path> [--ignore-case | -i]` (plus `--help` / `-h`).
   - Returns `Err(String)` with clear usage instructions on invalid/missing arguments or unknown flags.
2. Matcher & Highlighter (`Matcher` / `highlight_line`):
   - Stores `pattern` and `ignore_case: bool`.
   - Precomputes normalized pattern once before scanning lines (avoiding repeated per-line lowercasing allocations where possible).
   - Highlights matches using ANSI bold red: `\x1b[1;31m<match>\x1b[0m`.
   - Must be 100% UTF-8 safe (ASCII, Cyrillic, emojis) and handle case-insensitive index mapping safely even if case conversion changes byte lengths.
3. Streaming Runner (`run(config, writer)`):
   - Reads the file line by line with 1-based line numbers (`<line_number>: <highlighted_text>`).
   - Accepts `writer: &mut impl io::Write` so output and I/O behavior can be unit-tested cleanly without spawning child processes.
   - If no line matches, the program prints `No matches found.` so an empty result is unambiguous.
4. Unit Tests (`#[cfg(test)]`):
   - Cover CLI argument parsing (valid, missing/invalid args, `-i` / `--ignore-case`, `--help`).
   - Cover case-sensitive/insensitive matching, multiple matches per line, non-matching lines, empty pattern handling, and UTF-8 (Cyrillic, emojis).
   - Cover missing/unreadable file errors and `run` output via an in-memory buffer (`Vec<u8>`).

### 3. README.md Requirements
Create `README.md` in the project root that clearly covers:
- What `toy-program2` does and how to build/run/test it (`cargo build`, `cargo test`, `wc -l src/main.rs`, usage examples).
- What changed compared with `toy-program` (first version) and **why** each change was made (e.g., cleaner modular decomposition, injectable `io::Write` writer for testability, precomputing pattern outside the line loop, strict avoidance of `.unwrap()` in runtime paths, safer UTF-8/case-insensitive handling, staying strictly within <= 200 lines).

Produce `src/main.rs` (<= 200 lines) and `README.md`.
```

## Build, run, and test

```sh
cargo build --release
cargo test
wc -l src/main.rs
```

`src/main.rs` is 200 lines including unit tests, so it stays within the 200-line
limit.

Run the binary directly after building:

```sh
./target/release/mini-grep <pattern> <file_path> [--ignore-case|-i]
```

or through Cargo:

```sh
cargo run -- <pattern> <file_path> [--ignore-case|-i]
```

### Usage examples

The project includes the shared sample file `examples/sample.txt`:

```text
Hello world from Rust! 🦀
Rust is a systems programming language.
Привіт, світ! Rust чудовий. 🚀
RUST handles memory safety without a garbage collector.
rust and safety are key concepts 🛡️.
```

Run these commands from the `toy-program2` project root.

**Case-sensitive search:**

```sh
cargo run -- "Rust" examples/sample.txt
```

**Case-insensitive search (`--ignore-case` or `-i`):**

```sh
cargo run -- "rust" examples/sample.txt --ignore-case
```

or using the short flag:

```sh
cargo run -- "rust" examples/sample.txt -i
```

**UTF-8 safety check (searching for Cyrillic text):**

```sh
cargo run -- "світ" examples/sample.txt
```

**Emoji / multi-byte character safety check:**

```sh
cargo run -- "🦀" examples/sample.txt
```

**Non-existent pattern check (when the search term is not found):**

```sh
cargo run -- "NonExistentWord123" examples/sample.txt
```

If no line matches, the program prints `No matches found.` so an empty result
is unambiguous.

**Help:**

```sh
cargo run -- --help
```

Example output for the case-insensitive search (matches are bold red in a
terminal):

```text
1: Hello world from \x1b[1;31mRust\x1b[0m! 🦀
2: \x1b[1;31mRust\x1b[0m is a systems programming language.
3: Привіт, світ! \x1b[1;31mRust\x1b[0m чудовий. 🚀
4: \x1b[1;31mRUST\x1b[0m handles memory safety without a garbage collector.
5: \x1b[1;31mrust\x1b[0m and safety are key concepts 🛡️.
```

### Exit codes

| Code | Meaning |
| ---- | ------- |
| `0` | Search completed successfully, help was requested, or no matches were found |
| `1` | File open/read or output I/O error |
| `2` | Missing, empty, or invalid command-line arguments |

## Architecture

`src/main.rs` is split into four focused parts:

1. **`Config` and `parse_args`** parse `<pattern> <file_path>` plus
   `-i` / `--ignore-case`. `-h` / `--help` returns a help result. Missing
   arguments, empty patterns, and unknown flags return an error containing the
   usage line.
2. **`Matcher` and `highlight_line`** own matching and ANSI formatting.
   `Matcher::new` precomputes the lowercased pattern once, outside the
   per-line loop. Case-sensitive matching uses `str::match_indices`; highlighting
   only slices at byte offsets produced by the matcher.
3. **`run(config, writer)`** opens the file with `File`, reads it through
   `BufReader::lines`, and writes matches to any `impl io::Write`. The injected
   writer makes output behavior directly testable with an in-memory `Vec<u8>`.
4. **`#[cfg(test)]` tests** cover argument parsing, help, invalid arguments,
   case-sensitive and case-insensitive matching, multiple matches, empty
   patterns, Cyrillic and emoji text, ANSI formatting, file errors, and
   `run` output.

### UTF-8 and case-insensitive mapping

Case-insensitive matching cannot simply lowercase a line and reuse the same
byte offsets: Unicode case conversion can change byte lengths, and some
characters expand to multiple characters (for example `İ` lowercases to
`i` plus a combining dot).

`fold_with_map` therefore lowercases the line one character at a time and
records, for every byte of the folded text, the byte span of the original
character that produced it. `Matcher::ranges` searches the folded text and maps
each match back to the original UTF-8 character boundaries. Highlighting then
slices the original line only at those boundaries. This keeps ASCII, Cyrillic,
emoji, and expanding case mappings safe without panics or broken output.

## Changes from toy-program and why

| Change | Reason |
| ------ | ------ |
| Introduced a `Config` type and a dedicated `parse_args` function. | Keeps CLI parsing separate from searching and makes invalid-input behavior consistent and testable. |
| Added explicit `-h` / `--help` handling and a single `USAGE` constant. | Help output and error messages now stay in sync instead of being duplicated. |
| Moved matching into a `Matcher` that precomputes the normalized pattern. | The previous per-line approach repeatedly lowercased the pattern for every line. Precomputing avoids that repeated allocation and keeps matching logic in one place. |
| Added `run(config, writer: &mut impl io::Write)`. | The first version wrote directly with `println!`, which made output hard to test. The injectable writer lets tests assert exact numbered/highlighted output without spawning a process. |
| Kept streaming through `BufReader::lines()`. | Preserves bounded memory use and avoids `fs::read_to_string`, so large files are processed incrementally. |
| Replaced ad-hoc case-insensitive substring comparisons with folded-text matching plus an original-byte map. | Guarantees that slicing stays on UTF-8 boundaries even when lowercasing changes byte lengths or expands one character into several. |
| Removed `.unwrap()` and `panic!` from all runtime and error paths. | Missing files, read failures, write failures, and bad arguments now return descriptive errors and clean `ExitCode` values instead of crashing. |
| Used `env::args_os` with lossy conversion. | Avoids a panic on non-UTF-8 process arguments while still producing a normal search or argument error. |
| Rejected empty patterns at parse time. | Avoids ambiguous “match everything” behavior and prevents empty-match edge cases in the matcher. |
| Added a `No matches found.` message when nothing matches. | Previously a no-match run produced no output, making it unclear whether the program ran correctly. |
| Consolidated tests around parsing, matching/formatting, successful `run` output, and file errors. | Covers the required behavior while keeping the complete implementation, tests included, under 200 lines. |

## Verification

```sh
cargo test
wc -l src/main.rs
```

The test suite includes:

- valid argument parsing, `-i`, `--ignore-case`, `--help`, and `-h`;
- missing, extra, empty, and unknown arguments;
- case-sensitive and case-insensitive matching;
- multiple matches per line and non-matching lines;
- empty-pattern behavior;
- the `No matches found.` message for a search with no hits;
- Cyrillic, emoji, and expanding case-fold mappings;
- ANSI bold-red output formatting;
- missing and unreadable file errors;
- end-to-end `run` output captured in a `Vec<u8>`.
