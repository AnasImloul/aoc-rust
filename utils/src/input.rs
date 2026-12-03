//! Locating and reading the puzzle input.
//!
//! Files live in the day's `data/` folder; the day directory comes from `AOC_DAY_DIR` (set by `aoc run`), else from
//! `CARGO_MANIFEST_DIR` (set by `cargo run`), else the current directory.
//! `--example` / `-e` (or `AOC_EXAMPLE=1`) switches `use_example()` on; `day!` then runs on the
//! cases of `examples.toml` instead of `input.txt`.

use crate::parse;
use std::{
    env,
    fmt::Debug,
    fs,
    path::PathBuf,
    str::FromStr,
    sync::atomic::{AtomicBool, Ordering},
};

static EXAMPLE_MODE: AtomicBool = AtomicBool::new(false);

/// Makes `use_example()` true for the rest of the process (the example tests call this).
pub fn force_example() {
    EXAMPLE_MODE.store(true, Ordering::Relaxed);
}

pub fn use_example() -> bool {
    EXAMPLE_MODE.load(Ordering::Relaxed)
        || env::var("AOC_EXAMPLE").map_or(false, |v| !v.is_empty() && v != "0")
        || env::args().skip(1).any(|a| a == "--example" || a == "-e")
}

pub fn day_dir() -> PathBuf {
    env::var_os("AOC_DAY_DIR")
        .or_else(|| env::var_os("CARGO_MANIFEST_DIR"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn data_dir() -> PathBuf {
    day_dir().join("data")
}

pub fn input_path() -> PathBuf {
    data_dir().join(if use_example() {
        "example.txt"
    } else {
        "input.txt"
    })
}

/// Entire file as one string, with trailing newlines removed.
pub fn read_all() -> String {
    let path = input_path();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "could not read {}: {e}\n(hint: `aoc fetch` downloads the input)",
            path.display()
        )
    });
    text.trim_end_matches(|c| c == '\n' || c == '\r')
        .to_string()
}

/// One `String` per line.
pub fn read_lines() -> Vec<String> {
    parse::lines(&read_all())
}

/// Whitespace-separated tokens.
pub fn read_tokens() -> Vec<String> {
    parse::tokens(&read_all())
}

/// One parsed value per line (panics with the line number on a bad line).
pub fn read_parsed<T: FromStr>() -> Vec<T>
where
    T::Err: Debug,
{
    parse::parsed(&read_all())
}

/// Character grid, one row per line.
pub fn read_grid() -> Vec<Vec<char>> {
    parse::grid(&read_all())
}

/// Blocks of lines separated by blank lines.
pub fn read_paragraphs() -> Vec<Vec<String>> {
    parse::paragraphs(&read_all())
}

/// Every integer found anywhere in the input (negatives included).
pub fn read_ints() -> Vec<i64> {
    parse::ints(&read_all())
}

/// Integers found on each line.
pub fn read_ints_per_line() -> Vec<Vec<i64>> {
    parse::ints_per_line(&read_all())
}
