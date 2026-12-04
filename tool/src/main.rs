mod client;
mod paths;
mod scaffold;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use client::Client;
use paths::{find_root, resolve, Day};
use std::{fs, path::Path, process::Command};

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
    /// Run a day many times and report timing stats (min, median, mean, max, stddev)
    Bench {
        day: u8,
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
        } => {
            let mut args = vec!["--bench".to_string()];
            if let Some(n) = iterations {
                args.push(format!("--iterations={n}"));
            }
            launch(day, part, year, example, debug, &args)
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

/// Builds and runs the binary of a day, then exits with its status.
fn launch(
    day: u8,
    part: Option<u8>,
    year: Option<i32>,
    example: bool,
    debug: bool,
    extra_args: &[String],
) -> Result<()> {
    if let Some(part) = part {
        if !(1..=2).contains(&part) {
            bail!("part must be 1 or 2, got {part}");
        }
    }
    let d = resolve(Some(day), year)?;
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
    let status = cmd.status().context("failed to launch cargo")?;
    std::process::exit(status.code().unwrap_or(1));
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
