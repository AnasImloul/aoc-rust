//! The `day!` macro and the runtime behind it.
//!
//! ```ignore
//! use utils::*;
//!
//! day!(parse, part1, part2);
//!
//! fn parse(input: &str) -> Vec<i64> { parse::parsed(input) }
//! fn part1(nums: &[i64]) -> i64 { ... }
//! fn part2(nums: &[i64]) -> i64 { ... }
//! ```
//!
//! The binary runs both parts (or one: `-- 2`) on `input.txt`, or on the example with
//! `--example`. `cargo test` checks every part against `example*.txt` using the
//! expected values in the matching `example*.answers` (lines like `part1: 16`).

use crate::{data_dir, force_example, use_example};
use std::{collections::BTreeMap, fmt::Display, fs, path::Path, time::Instant};

#[macro_export]
macro_rules! day {
    ($parse:ident, $p1:ident) => {
        $crate::day!(@main $parse; 1 => $p1);
    };
    ($parse:ident, $p1:ident, $p2:ident) => {
        $crate::day!(@main $parse; 1 => $p1, 2 => $p2);
    };
    (@main $parse:ident; $($n:literal => $part:ident),+) => {
        fn main() {
            let cli = $crate::Cli::from_env(&[$($n),+]);
            let input = if cli.example { String::new() } else { $crate::read_all() };
            let shared = (!cli.example).then(|| $crate::timed("parse", || $parse(&input)));
            $(
                if cli.wants($n) {
                    let (text, owned);
                    let data = match &shared {
                        Some(data) => data,
                        None => {
                            text = $crate::example_input($n);
                            owned = $parse(&text);
                            &owned
                        }
                    };
                    $crate::report($n, || $part(data));
                }
            )+
        }

        #[cfg(test)]
        mod examples {
            $(
                mod $part {
                    use super::super::*;

                    #[test]
                    fn example() {
                        $crate::check_examples(concat!(env!("CARGO_MANIFEST_DIR"), "/data"), $n, |input| {
                            $part(&$parse(input))
                        });
                    }
                }
            )+
        }
    };
}

pub struct Cli {
    pub example: bool,
    part: Option<u8>,
}

impl Cli {
    /// Reads `[part] [--example]`; exits with a message if the part isn't one of `parts`.
    pub fn from_env(parts: &[u8]) -> Self {
        let part = std::env::args().skip(1).find_map(|a| a.parse::<u8>().ok());
        if let Some(p) = part.filter(|p| !parts.contains(p)) {
            eprintln!("error: part {p} is not defined in this day (defined: {parts:?})");
            std::process::exit(2);
        }
        Cli {
            example: use_example(),
            part,
        }
    }

    pub fn wants(&self, part: u8) -> bool {
        self.part.is_none_or(|p| p == part)
    }
}

/// Runs `f`, printing how long it took to stderr.
pub fn timed<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = f();
    eprintln!("{label}: [{:.2?}]", start.elapsed());
    value
}

pub fn report<T: Display>(part: u8, f: impl FnOnce() -> T) {
    let answer = timed(&format!("part {part}"), f);
    println!("part {part}: {answer}");
}

pub struct Case {
    pub name: String,
    pub input: String,
    answers: BTreeMap<u8, String>,
}

impl Case {
    pub fn answer(&self, part: u8) -> Option<&str> {
        self.answers.get(&part).map(String::as_str)
    }
}

/// `part2:` at the start of a line, with an optional first line of the answer after it.
fn answer_header(line: &str) -> Option<(u8, &str)> {
    let (key, rest) = line.split_once(':')?;
    Some((key.strip_prefix("part")?.parse().ok()?, rest))
}

/// Parses `part1: 16` lines. An answer continues over the following lines until the
/// next `partN:` header, so multi-line answers (letter grids) can be written as is.
fn parse_answers(text: &str) -> BTreeMap<u8, String> {
    let mut answers: BTreeMap<u8, Vec<&str>> = BTreeMap::new();
    let mut current = None;
    for line in text.lines() {
        if let Some((part, rest)) = answer_header(line) {
            current = Some(part);
            let lines = answers.entry(part).or_default();
            if !rest.trim().is_empty() {
                lines.push(rest.trim());
            }
        } else if let Some(part) = current {
            answers.entry(part).or_default().push(line);
        }
    }
    answers
        .into_iter()
        .map(|(part, lines)| (part, lines.join("\n").trim_end().to_string()))
        .collect()
}

/// Rows of `input<TAB>part<TAB>answer`, one single-line case each.
fn parse_tsv(text: &str) -> Vec<Case> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let mut cols = line.split('\t');
            let (input, part, answer) = (cols.next()?, cols.next()?, cols.next()?);
            Some(Case {
                name: format!("cases.tsv:{}", i + 1),
                input: input.to_string(),
                answers: BTreeMap::from([(part.trim().parse().ok()?, answer.trim().to_string())]),
            })
        })
        .collect()
}

/// Every `example.txt`, `example2.txt`, ... in `dir` with its `.answers` file, in that order,
/// then the rows of `cases.tsv`.
pub fn example_cases(dir: &Path) -> Vec<Case> {
    let mut found: Vec<(u32, String)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stem = name.strip_suffix(".txt")?.to_string();
            let n = match stem.strip_prefix("example")? {
                "" => 1,
                digits => digits.parse().ok()?,
            };
            Some((n, stem))
        })
        .collect();
    found.sort();
    let tsv = fs::read_to_string(dir.join("cases.tsv")).unwrap_or_default();
    found
        .into_iter()
        .map(|(_, stem)| Case {
            input: fs::read_to_string(dir.join(format!("{stem}.txt")))
                .map(|s| s.trim_end_matches(['\n', '\r']).to_string())
                .unwrap_or_default(),
            answers: fs::read_to_string(dir.join(format!("{stem}.answers")))
                .map(|s| parse_answers(&s))
                .unwrap_or_default(),
            name: stem,
        })
        .chain(parse_tsv(&tsv))
        .collect()
}

/// The example to run a part on: the first one that has an answer for it, else `example.txt`.
pub fn example_input(part: u8) -> String {
    let cases = example_cases(&data_dir());
    cases
        .iter()
        .find(|c| c.answer(part).is_some())
        .or_else(|| cases.first())
        .map(|c| c.input.clone())
        .unwrap_or_else(|| panic!("no example.txt in {}", data_dir().display()))
}

/// Test body: every example with an answer for `part` must produce it.
pub fn check_examples<T: Display>(dir: &str, part: u8, solve: impl Fn(&str) -> T) {
    force_example();
    let mut checked = 0;
    for case in example_cases(Path::new(dir)) {
        if let Some(expected) = case.answer(part) {
            assert_eq!(
                solve(&case.input).to_string().trim_end(),
                expected,
                "{} part {part}",
                case.name
            );
            checked += 1;
        }
    }
    if checked == 0 {
        eprintln!("part {part}: no example answer recorded, nothing checked");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cases_and_answers() {
        let dir = std::env::temp_dir().join(format!("aoc-utils-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("example.txt"), "a\n").unwrap();
        fs::write(dir.join("example.answers"), "part1: 3\n\npart2:  7 \n").unwrap();
        fs::write(dir.join("example2.txt"), "b\n").unwrap();
        fs::write(dir.join("notes.txt"), "x").unwrap();

        let cases = example_cases(&dir);
        fs::remove_dir_all(&dir).unwrap();

        assert_eq!(cases.len(), 2);
        assert_eq!(
            (cases[0].name.as_str(), cases[0].input.as_str()),
            ("example", "a")
        );
        assert_eq!(cases[0].answer(1), Some("3"));
        assert_eq!(cases[0].answer(2), Some("7"));
        assert_eq!(cases[1].name, "example2");
        assert_eq!(cases[1].answer(1), None);
    }

    #[test]
    fn multi_line_answers_and_tsv_rows() {
        let answers = parse_answers("part1: 13\npart2:\n##.\n .#\n\n");
        assert_eq!(answers[&1], "13");
        assert_eq!(answers[&2], "##.\n .#");

        let rows = parse_tsv("roygbv\t1\t11\nvbgyor\t2\t30\nbroken\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[1].input.as_str(), rows[1].answer(2)),
            ("vbgyor", Some("30"))
        );
        assert_eq!(rows[0].answer(2), None);
    }
}
