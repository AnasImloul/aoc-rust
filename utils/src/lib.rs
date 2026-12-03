//! Shared helpers for Advent of Code solutions.
//!
//! `use utils::*;` gives you `day!`, the `read_*` functions, `parse::*` (the same parsers
//! working on `&str`), `Grid`, `Point` and `run`.

pub mod day;
pub mod grid;
pub mod input;
pub mod parse;

pub use day::{
    bench, bench_header, check_examples, example_cases, example_input, report, timed, Cli,
};
pub use grid::{Grid, Point, DIRS4, DIRS8};
pub use input::*;
pub use itertools::{iproduct, Itertools};

/// Runs `f`, prints its answer to stdout and the elapsed time to stderr.
pub fn run<T: std::fmt::Display>(f: impl FnOnce() -> T) {
    let start = std::time::Instant::now();
    let answer = f();
    let elapsed = start.elapsed();
    println!("{answer}");
    eprintln!("[{elapsed:.2?}]");
}
