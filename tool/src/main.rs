mod client;
mod html;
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
        /// Choose the example input interactively when it can't be found with confidence
        #[arg(long)]
        pick: bool,
    },
    /// Unlock part 2: refresh the puzzle text and scaffold part2.rs (default: today)
    Next {
        day: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Choose the example input interactively when it can't be found with confidence
        #[arg(long)]
        pick: bool,
    },
    /// Download input and/or puzzle text (skipped if already cached)
    Fetch {
        day: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Only the puzzle input
        #[arg(long)]
        input: bool,
        /// Only the puzzle description
        #[arg(long)]
        puzzle: bool,
        /// Download again even if cached
        #[arg(long)]
        force: bool,
    },
    /// Run one part of a day, or both parts (built once, then timed) if no part is given
    Run {
        day: u8,
        part: Option<u8>,
        #[arg(short, long)]
        year: Option<i32>,
        /// Use example.txt instead of input.txt
        #[arg(short, long)]
        example: bool,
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
            pick,
        } => {
            let d = resolve(day, year)?;
            let root = find_root()?;
            println!("Scaffolding {} day {}", d.year, d.day);
            scaffold::create_day(&root, &d)?;
            if !no_fetch {
                match fetch(&root, &d, true, true, false) {
                    Ok(Some(page)) => offer_example(&root, &d, 1, &page, pick)?,
                    Ok(None) => {}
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
        Cmd::Fetch {
            day,
            year,
            input,
            puzzle,
            force,
        } => {
            let d = resolve(day, year)?;
            fetch(&find_root()?, &d, input, puzzle, force).map(|_| ())
        }
        Cmd::Next { day, year, pick } => {
            let d = resolve(day, year)?;
            let root = find_root()?;
            if !d.dir(&root).join("Cargo.toml").is_file() {
                bail!(
                    "{} day {} does not exist; run `aoc new` first",
                    d.year,
                    d.day
                );
            }
            let page = fetch(&root, &d, false, true, true)?.context("no puzzle page downloaded")?;
            if html::part_count(&page) < 2 {
                bail!("part 2 is not unlocked yet; submit your part 1 answer on the site first");
            }
            scaffold::create_part2(&root, &d)?;
            offer_example(&root, &d, 2, &page, pick)?;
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
        } => {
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
            let pkg = d.pkg();
            let Some(part) = part else {
                return run_both(&root, &dir, &d, example, debug);
            };
            let bin = format!("{pkg}-part{part}");
            let mut cmd = Command::new("cargo");
            cmd.current_dir(&root)
                .env("AOC_DAY_DIR", &dir)
                .args(["run", "-q"]);
            if !debug {
                cmd.arg("--release");
            }
            cmd.args(["-p", pkg.as_str(), "--bin", bin.as_str()]);
            if example {
                cmd.args(["--", "--example"]);
            }
            let status = cmd.status().context("failed to launch cargo")?;
            std::process::exit(status.code().unwrap_or(1));
        }
        Cmd::Test { day, part, year } => {
            if let Some(part) = part {
                if !(1..=2).contains(&part) {
                    bail!("part must be 1 or 2, got {part}");
                }
            }
            let d = resolve(day, year)?;
            let root = find_root()?;
            let pkg = d.pkg();
            let mut cmd = Command::new("cargo");
            cmd.current_dir(&root).args(["test", "-p", pkg.as_str()]);
            if let Some(part) = part {
                cmd.args(["--bin", format!("{pkg}-part{part}").as_str()]);
            }
            let status = cmd.status().context("failed to launch cargo")?;
            std::process::exit(status.code().unwrap_or(1));
        }
    }
}

/// Builds the day once, then runs the part binaries directly so compile time and
/// cargo's startup are not part of the timings the binaries print.
fn run_both(root: &Path, dir: &Path, d: &Day, example: bool, debug: bool) -> Result<()> {
    let pkg = d.pkg();
    let mut build = Command::new("cargo");
    build.current_dir(root).args(["build", "-q"]);
    if !debug {
        build.arg("--release");
    }
    build.args(["-p", pkg.as_str(), "--bins"]);
    if !build.status().context("failed to launch cargo")?.success() {
        std::process::exit(1);
    }

    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let target = target.join(if debug { "debug" } else { "release" });

    let mut failed = false;
    for part in [1, 2] {
        if part == 2 && !dir.join("src/bin/part2.rs").is_file() {
            println!("part 2 not scaffolded yet (run `aoc next {}`)", d.day);
            break;
        }
        println!("part {part}");
        let mut cmd = Command::new(target.join(format!("{pkg}-part{part}")));
        cmd.env("AOC_DAY_DIR", dir);
        if example {
            cmd.arg("--example");
        }
        let status = cmd.status().context("failed to run part binary")?;
        failed |= !status.success();
    }
    if failed {
        std::process::exit(1);
    }
    Ok(())
}

fn is_nonempty(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false)
}

/// Downloads input and/or puzzle text. Cached files are never re-downloaded
/// unless `force` is set, and the network is not touched if nothing is needed.
fn fetch(root: &Path, d: &Day, input: bool, puzzle: bool, force: bool) -> Result<Option<String>> {
    let (input, puzzle) = if !input && !puzzle {
        (true, true)
    } else {
        (input, puzzle)
    };
    let dir = d.dir(root);
    fs::create_dir_all(&dir)?;
    let input_path = dir.join("input.txt");
    let puzzle_path = dir.join("puzzle.md");

    let need_input = input && (force || !is_nonempty(&input_path));
    let need_puzzle = puzzle && (force || !puzzle_path.exists());
    if input && !need_input {
        println!("  input.txt cached, skipping (--force to re-download)");
    }
    if puzzle && !need_puzzle {
        println!("  puzzle.md cached, skipping (--force to re-download)");
    }
    if !need_input && !need_puzzle {
        return Ok(None);
    }

    let client = Client::new()?;
    let mut fetched = None;
    if need_input {
        let text = client.input(d)?;
        fs::write(&input_path, text)?;
        println!("  saved input.txt");
    }
    if need_puzzle {
        let page = client.puzzle_page(d)?;
        let (md, parts) = html::articles_to_markdown(&page);
        if parts == 0 {
            bail!("no puzzle text found on the page (is your session cookie valid?)");
        }
        fs::write(&puzzle_path, md)?;
        fs::write(dir.join("page.html"), &page)?;
        println!("  saved puzzle.md ({parts} part(s))");
        if parts == 1 {
            println!(
                "  note: part 2 appears after you solve part 1; then run `aoc next {}`",
                d.day
            );
        }
        fetched = Some(page);
    }
    Ok(fetched)
}

/// Writes the example when the parser is confident; otherwise lists what it
/// found (or, with `pick`, asks which one to use) and leaves the files alone.
fn offer_example(root: &Path, d: &Day, part: u8, page: &str, pick: bool) -> Result<()> {
    let mut cases = html::examples(page, part as usize);
    if !cases.is_empty() {
        let rest = cases.split_off(1);
        scaffold::apply_example(root, d, part, &cases[0])?;
        return scaffold::add_extra_cases(root, d, part, &rest);
    }
    let candidates = html::candidates(page, part as usize);
    if candidates.is_empty() {
        eprintln!("  note: no example found for part {part}; fill in the example and test by hand");
        return Ok(());
    }
    eprintln!("  note: no confident example for part {part}; candidates:");
    for (i, c) in candidates.iter().enumerate() {
        let first = c.input.lines().next().unwrap_or("");
        let more = if c.input.trim().lines().count() > 1 {
            " ..."
        } else {
            ""
        };
        let answer = c
            .answer
            .as_deref()
            .map_or(String::new(), |a| format!("  ->  {a}"));
        eprintln!("    {}) {:.60}{more}{answer}", i + 1, first);
    }
    if !pick {
        eprintln!("  (run again with --pick to choose one)");
        return Ok(());
    }
    let Some(choice) = prompt("  example number (enter to skip): ")?
        .parse::<usize>()
        .ok()
        .and_then(|n| candidates.get(n.checked_sub(1)?))
    else {
        return Ok(());
    };
    let mut input = choice.input.clone();
    if !input.ends_with('\n') {
        input.push('\n');
    }
    let guess = choice.answer.clone().unwrap_or_default();
    let typed = prompt(&format!("  expected answer [{guess}] (enter to accept): "))?;
    let answer = Some(if typed.is_empty() { guess } else { typed }).filter(|a| !a.is_empty());
    scaffold::apply_example(
        root,
        d,
        part,
        &html::Example {
            input,
            answer,
            confident: true,
        },
    )
}

fn prompt(msg: &str) -> Result<String> {
    use std::io::{BufRead, Write};
    eprint!("{msg}");
    std::io::stderr().flush()?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_string())
}
