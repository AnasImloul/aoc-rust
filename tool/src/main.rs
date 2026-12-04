mod client;
mod paths;
mod scaffold;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use client::Client;
use paths::{current_year, discover, find_root, resolve, Day};
use std::{
    fs,
    path::Path,
    process::{Command, ExitStatus},
};

#[derive(Parser)]
#[command(name = "aoc", version = concat!(env!("CARGO_PKG_VERSION"), " (", env!("AOC_GIT_HASH"), ")"), about = "Advent of Code scaffolding and runner")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create the folder for a day (default: today) and download its input
    New {
        day: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Only create files; do not touch the network
        #[arg(long)]
        no_fetch: bool,
    },
    /// Scaffold part 2 after solving part 1 (default: today)
    Next {
        day: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
    },
    /// Download the puzzle input (skipped if already cached)
    Fetch {
        day: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Download again even if cached
        #[arg(long)]
        force: bool,
    },
    /// Run one part of a day, or both parts if no part is given
    Run {
        day: u8,
        part: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Use the first case of examples.toml instead of input.txt
        #[arg(short, long)]
        example: bool,
        /// Build in debug mode (default is release)
        #[arg(long)]
        debug: bool,
    },
    /// Run a day many times and report timing stats (min, median, mean, max, stddev).
    /// Without a day, benchmarks every day of the year (default: current year).
    Bench {
        day: Option<u8>,
        part: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Use the first case of examples.toml instead of input.txt
        #[arg(short, long)]
        example: bool,
        /// Number of timed runs per part (default: keep going for about a second)
        #[arg(short = 'n', long)]
        iterations: Option<usize>,
        /// Build in debug mode (default is release)
        #[arg(long)]
        debug: bool,
        /// Benchmark every day of every year
        #[arg(long)]
        all: bool,
    },
    /// Run the tests of a day (default: today), optionally of one part only
    Test {
        day: Option<u8>,
        part: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
    },
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::New {
            day,
            year,
            no_fetch,
        } => {
            let d = resolve(day, year)?;
            let root = find_root()?;
            println!("Scaffolding {} day {}", d.year, d.day);
            scaffold::create_day(&root, &d)?;
            scaffold::sync_lockfile(&root);
            if !no_fetch {
                match fetch(&root, &d, false) {
                    Ok(()) => {}
                    Err(e) => {
                        eprintln!("warning: files were created, but the download failed: {e:#}");
                        eprintln!(
                            "         retry with `aoc fetch {} --year {}`",
                            d.day, d.year
                        );
                    }
                }
            }
            println!(
                "Ready. Try: aoc run {} 1 --example --year {}",
                d.day, d.year
            );
            Ok(())
        }
        Cmd::Fetch { day, year, force } => {
            let d = resolve(day, year)?;
            fetch(&find_root()?, &d, force)
        }
        Cmd::Next { day, year } => {
            let d = resolve(day, year)?;
            let root = find_root()?;
            if !d.dir(&root).join("Cargo.toml").is_file() {
                bail!(
                    "{} day {} does not exist; run `aoc new` first",
                    d.year,
                    d.day
                );
            }
            scaffold::create_part2(&root, &d)?;
            println!(
                "Ready. Try: aoc run {} 2 --example --year {}",
                d.day, d.year
            );
            Ok(())
        }
        Cmd::Run {
            day,
            part,
            year,
            example,
            debug,
        } => launch(day, part, year, example, debug, &[]),
        Cmd::Bench {
            day,
            part,
            year,
            example,
            iterations,
            debug,
            all,
        } => {
            let mut args = vec!["--bench".to_string()];
            if let Some(n) = iterations {
                args.push(format!("--iterations={n}"));
            }
            match day {
                Some(day) if !all => launch(day, part, year, example, debug, &args),
                Some(_) => bail!("--all cannot be combined with a day"),
                None if all && year.is_some() => bail!("--all cannot be combined with --year"),
                None => bench_many(
                    if all {
                        None
                    } else {
                        Some(year.unwrap_or_else(current_year))
                    },
                    part,
                    example,
                    debug,
                    &args,
                ),
            }
        }
        Cmd::Test { day, part, year } => {
            if let Some(part) = part {
                if !(1..=2).contains(&part) {
                    bail!("part must be 1 or 2, got {part}");
                }
            }
            let d = resolve(day, year)?;
            let root = find_root()?;
            let mut cmd = Command::new("cargo");
            cmd.current_dir(&root)
                .args(["test", "-p", d.pkg().as_str()]);
            if let Some(part) = part {
                cmd.args(["--", format!("examples::part{part}").as_str()]);
            }
            let status = cmd.status().context("failed to launch cargo")?;
            std::process::exit(status.code().unwrap_or(1));
        }
    }
}

/// Builds and runs the binary of a day and returns its exit status.
fn run_day(
    d: &Day,
    part: Option<u8>,
    example: bool,
    debug: bool,
    extra_args: &[String],
) -> Result<ExitStatus> {
    if let Some(part) = part {
        if !(1..=2).contains(&part) {
            bail!("part must be 1 or 2, got {part}");
        }
    }
    let root = find_root()?;
    let dir = d.dir(&root);
    if !dir.join("Cargo.toml").is_file() {
        bail!(
            "{} does not exist; run `aoc new {} --year {}` first",
            dir.display(),
            d.day,
            d.year
        );
    }
    let mut cmd = Command::new("cargo");
    cmd.current_dir(&root)
        .env("AOC_DAY_DIR", &dir)
        .args(["run", "-q"]);
    if !debug {
        cmd.arg("--release");
    }
    cmd.args(["-p", d.pkg().as_str(), "--"]);
    if let Some(part) = part {
        cmd.arg(part.to_string());
    }
    if example {
        cmd.arg("--example");
    }
    cmd.args(extra_args);
    cmd.status().context("failed to launch cargo")
}

/// Runs a single day, then exits with its status.
fn launch(
    day: u8,
    part: Option<u8>,
    year: Option<i32>,
    example: bool,
    debug: bool,
    extra_args: &[String],
) -> Result<()> {
    let d = resolve(Some(day), year)?;
    let status = run_day(&d, part, example, debug, extra_args)?;
    std::process::exit(status.code().unwrap_or(1));
}

/// Benchmarks every existing day of `year` (or of every year if `None`).
/// Days without an input are skipped unless `example` is set; failures do not stop the run.
fn bench_many(
    year: Option<i32>,
    part: Option<u8>,
    example: bool,
    debug: bool,
    extra_args: &[String],
) -> Result<()> {
    let root = find_root()?;
    let days = discover(&root, year)?;
    if days.is_empty() {
        match year {
            Some(y) => bail!("no days found for {y}"),
            None => bail!("no days found"),
        }
    }
    let mut failed = Vec::new();
    let mut skipped = Vec::new();
    for d in days {
        if !example && !is_nonempty(&d.dir(&root).join("data").join("input.txt")) {
            skipped.push(d);
            continue;
        }
        println!("== {} day {:02} ==", d.year, d.day);
        match run_day(&d, part, example, debug, extra_args) {
            Ok(s) if s.success() => {}
            Ok(_) => failed.push(d),
            Err(e) => {
                eprintln!("error: {e:#}");
                failed.push(d);
            }
        }
        println!();
    }
    let label = |d: &Day| format!("{} day {:02}", d.year, d.day);
    if !skipped.is_empty() {
        let list: Vec<_> = skipped.iter().map(label).collect();
        println!("Skipped (no input.txt): {}", list.join(", "));
    }
    if !failed.is_empty() {
        let list: Vec<_> = failed.iter().map(label).collect();
        bail!("failed: {}", list.join(", "));
    }
    Ok(())
}

fn is_nonempty(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false)
}

/// Downloads the puzzle input. A cached file is not downloaded again unless `force` is set.
fn fetch(root: &Path, d: &Day, force: bool) -> Result<()> {
    let data = d.dir(root).join("data");
    fs::create_dir_all(&data)?;
    let input_path = data.join("input.txt");
    if !force && is_nonempty(&input_path) {
        println!("  input.txt cached, skipping (--force to re-download)");
        return Ok(());
    }
    let text = Client::new()?.input(d)?;
    fs::write(&input_path, text)?;
    println!("  saved input.txt");
    Ok(())
}
