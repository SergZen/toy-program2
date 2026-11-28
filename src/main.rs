use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process::ExitCode;
const USAGE: &str = "Usage: mini-grep <pattern> <file_path> [--ignore-case|-i]";
const HIGHLIGHT_START: &str = "\x1b[1;31m";
const HIGHLIGHT_END: &str = "\x1b[0m";
#[derive(Debug, PartialEq, Eq)]
struct Config {
    pattern: String,
    path: String,
    ignore_case: bool,
}
fn parse_args(args: &[String]) -> Result<Option<Config>, String> {
    let mut positional = Vec::new();
    let mut ignore_case = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "-i" | "--ignore-case" => ignore_case = true,
            flag if flag.starts_with('-') => return Err(format!("unknown option '{flag}'\n{USAGE}")),
            value => positional.push(value),
        }
    }
    if positional.len() != 2 || positional[0].is_empty() {
        return Err(format!("expected a non-empty <pattern> and <file_path>\n{USAGE}"));
    }
    Ok(Some(Config { pattern: positional[0].to_string(), path: positional[1].to_string(), ignore_case }))
}
struct Matcher {
    pattern: String,
    ignore_case: bool,
    folded_pattern: String,
}
impl Matcher {
    fn new(pattern: &str, ignore_case: bool) -> Self {
        let folded_pattern = if ignore_case { pattern.to_lowercase() } else { String::new() };
        Self { pattern: pattern.to_string(), ignore_case, folded_pattern }
    }
    fn ranges(&self, line: &str) -> Vec<(usize, usize)> {
        if self.pattern.is_empty() {
            return Vec::new();
        }
        if !self.ignore_case {
            return line.match_indices(&self.pattern).map(|(start, found)| (start, start + found.len())).collect();
        }
        if self.folded_pattern.is_empty() {
            return Vec::new();
        }
        let (folded, starts, ends) = fold_with_map(line);
        let mut ranges = Vec::new();
        let mut last_end = 0;
        for (start, found) in folded.match_indices(&self.folded_pattern) {
            let (original_start, original_end) = (starts[start], ends[start + found.len() - 1]);
            if original_start >= last_end {
                ranges.push((original_start, original_end));
                last_end = original_end;
            }
        }
        ranges
    }
}
/// Lowercases text while remembering the original byte span of every folded byte.
fn fold_with_map(text: &str) -> (String, Vec<usize>, Vec<usize>) {
    let mut folded = String::with_capacity(text.len());
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for (start, ch) in text.char_indices() {
        let end = start + ch.len_utf8();
        for lower in ch.to_lowercase() {
            folded.push(lower);
            starts.resize(folded.len(), start);
            ends.resize(folded.len(), end);
        }
    }
    starts.push(text.len());
    ends.push(text.len());
    (folded, starts, ends)
}
fn highlight_line(line: &str, ranges: &[(usize, usize)]) -> String {
    let mut output = String::with_capacity(line.len());
    let mut cursor = 0;
    for &(start, end) in ranges {
        output.push_str(&line[cursor..start]);
        output.push_str(HIGHLIGHT_START);
        output.push_str(&line[start..end]);
        output.push_str(HIGHLIGHT_END);
        cursor = end;
    }
    output.push_str(&line[cursor..]);
    output
}

fn run(config: &Config, writer: &mut impl Write) -> Result<(), String> {
    let file = File::open(&config.path).map_err(|error| format!("cannot open '{}': {error}", config.path))?;
    let reader = BufReader::new(file);
    let matcher = Matcher::new(&config.pattern, config.ignore_case);
    let mut found = false;
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| format!("cannot read '{}': {error}", config.path))?;
        let ranges = matcher.ranges(&line);
        if !ranges.is_empty() {
            found = true;
            writeln!(writer, "{}: {}", index + 1, highlight_line(&line, &ranges))
                .map_err(|error| format!("cannot write output: {error}"))?;
        }
    }
    if !found {
        writeln!(writer, "No matches found.").map_err(|e| format!("{e}"))?;
    }
    writer.flush().map_err(|error| format!("cannot flush output: {error}"))
}

fn fail(message: &str, code: u8) -> ExitCode {
    eprintln!("mini-grep: {message}");
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
    match parse_args(&args) {
        Ok(Some(config)) => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            run(&config, &mut writer).map_or_else(|error| fail(&error, 1), |()| ExitCode::SUCCESS)
        }
        Ok(None) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Err(error) => fail(&error, 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }
    fn config(pattern: &str, path: &str, ignore_case: bool) -> Config {
        Config { pattern: pattern.to_string(), path: path.to_string(), ignore_case }
    }
    fn rendered(line: &str, pattern: &str, ignore_case: bool) -> String {
        let matcher = Matcher::new(pattern, ignore_case);
        highlight_line(line, &matcher.ranges(line))
    }
    fn check(pattern: &str, ignore_case: bool, line: &str, expected: &[(usize, usize)]) {
        assert_eq!(Matcher::new(pattern, ignore_case).ranges(line), expected);
    }
    #[test]
    fn parses_arguments_flags_and_help() {
        let parse = |values: &[&str]| parse_args(&args(values));
        let expected = Ok(Some(config("needle", "file.txt", true)));
        assert_eq!(parse(&["needle", "file.txt", "-i"]), expected);
        assert_eq!(parse(&["--ignore-case", "needle", "file.txt"]), expected);
        assert_eq!(parse(&["--help"]), Ok(None));
        assert_eq!(parse(&["-h"]), Ok(None));
    }
    #[test]
    fn rejects_invalid_arguments() {
        let invalid: &[&[&str]] = &[&[], &["only"], &["a", "b", "c"], &["a", "b", "--x"], &["", "f"]];
        for values in invalid {
            assert!(parse_args(&args(values)).is_err());
        }
    }
    #[test]
    fn matches_and_formats_lines() {
        check("Rust", false, "Rust rust", &[(0, 4)]);
        check("rust", true, "Rust rust", &[(0, 4), (5, 9)]);
        check("", false, "anything", &[]);
        check("мир", true, "Привет, МИР!", &[(14, 20)]);
        check("😀", false, "a😀b", &[(1, 5)]);
        check("i", true, "İ", &[(0, 2)]);
        let expected = "\x1b[1;31mx\x1b[0m a \x1b[1;31mx\x1b[0m";
        assert_eq!(rendered("x a x", "x", false), expected);
        assert_eq!(rendered("plain", "missing", false), "plain");
    }
    #[test]
    fn run_writes_numbered_highlighted_matches() -> Result<(), String> {
        let path = env::temp_dir().join(format!("mini_grep_{}.txt", std::process::id()));
        std::fs::write(&path, "alpha\nBeta\nbeta\n").map_err(|error| error.to_string())?;
        let beta = config("beta", &path.to_string_lossy(), true);
        let mut output = Vec::new();
        run(&beta, &mut output)?;
        let mut empty = Vec::new();
        run(&config("missing", &path.to_string_lossy(), false), &mut empty)?;
        assert_eq!(String::from_utf8_lossy(&empty), "No matches found.\n");
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8(output).map_err(|error| error.to_string())?;
        assert_eq!(text, "2: \x1b[1;31mBeta\x1b[0m\n3: \x1b[1;31mbeta\x1b[0m\n");
        Ok(())
    }
    #[test]
    fn run_reports_file_errors() {
        let mut output = Vec::new();
        assert!(run(&config("x", "/no/such/mini-grep.txt", false), &mut output).is_err());
        assert!(run(&config("x", &env::temp_dir().to_string_lossy(), false), &mut output).is_err());
    }
}
