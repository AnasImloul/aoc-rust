use anyhow::{bail, Result};
use chrono::{Datelike, Duration, Utc};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub struct Day {
    pub year: i32,
    pub day: u8,
}

impl Day {
    /// Cargo package name, e.g. `y2026-day01`.
    pub fn pkg(&self) -> String {
        format!("y{}-day{:02}", self.year, self.day)
    }

    pub fn dir(&self, root: &Path) -> PathBuf {
        root.join(self.year.to_string())
            .join(format!("day{:02}", self.day))
    }
}

/// Finds the workspace root: `AOC_ROOT`, else the nearest ancestor of the current
/// directory that contains both `tool/` and `utils/`.
pub fn find_root() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("AOC_ROOT") {
        return Ok(PathBuf::from(p));
    }
    let cwd = std::env::current_dir()?;
    for dir in cwd.ancestors() {
        if dir.join("tool/Cargo.toml").is_file() && dir.join("utils/Cargo.toml").is_file() {
            return Ok(dir.to_path_buf());
        }
    }
    bail!("could not find the aoc workspace; run from inside it or set AOC_ROOT")
}

/// Fills in a missing year/day from the clock and validates both, so they are
/// always safe to use in file paths.
pub fn resolve(day: Option<u8>, year: Option<i32>) -> Result<Day> {
    // Puzzles unlock at midnight US Eastern (UTC-5 in December), wherever you are.
    let now = Utc::now() - Duration::hours(5);
    let year = year.unwrap_or_else(|| now.year());
    let day = match day {
        Some(d) => d,
        None if now.month() == 12 && now.day() <= 25 => now.day() as u8,
        None => bail!("no day given and it isn't an active AoC day; pass a day number"),
    };
    if !(1..=25).contains(&day) {
        bail!("day must be between 1 and 25, got {day}");
    }
    if !(2015..=2100).contains(&year) {
        bail!("year must be between 2015 and 2100, got {year}");
    }
    Ok(Day { year, day })
}
