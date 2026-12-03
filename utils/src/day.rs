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
//! `--example`. `cargo test` checks every part against the cases of `data/examples.toml`:
//!
//! ```toml
//! [[case]]
//! input = '''
//! 1 2 3
//! '''
//! part1 = 6
//! part2 = "multi-line answers work too"
//! ```
//!
//! A part is checked against every case that has a non-empty answer for it.

use crate::{data_dir, force_example, use_example};
use serde::Deserialize;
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

#[derive(Deserialize)]
#[serde(untagged)]
enum Answer {
    Number(i64),
    Text(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCase {
    #[serde(default)]
    input: String,
    part1: Option<Answer>,
    part2: Option<Answer>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExamplesFile {
    #[serde(default)]
    case: Vec<RawCase>,
}

fn parse_examples(text: &str) -> Result<Vec<Case>, toml::de::Error> {
    let file: ExamplesFile = toml::from_str(text)?;
    Ok(file
        .case
        .into_iter()
        .enumerate()
        .map(|(i, raw)| {
            let answers = [(1, raw.part1), (2, raw.part2)]
                .into_iter()
                .filter_map(|(part, answer)| {
                    let text = match answer? {
                        Answer::Number(n) => n.to_string(),
                        Answer::Text(t) => t.trim_end().to_string(),
                    };
                    (!text.trim().is_empty()).then_some((part, text))
                })
                .collect();
            Case {
                name: format!("case {}", i + 1),
                input: raw.input.trim_end_matches(['\n', '\r']).to_string(),
                answers,
            }
        })
        .collect())
}

/// The cases of `examples.toml` in `dir`, in file order.
pub fn example_cases(dir: &Path) -> Vec<Case> {
    let path = dir.join("examples.toml");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    parse_examples(&text).unwrap_or_else(|e| panic!("invalid {}:\n{e}", path.display()))
}

/// The example to run a part on: the first one that has an answer for it, else the first case.
pub fn example_input(part: u8) -> String {
    let cases = example_cases(&data_dir());
    cases
        .iter()
        .find(|c| c.answer(part).is_some())
        .or_else(|| cases.first())
        .map(|c| c.input.clone())
        .unwrap_or_else(|| panic!("no [[case]] in {}/examples.toml", data_dir().display()))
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
        let cases = parse_examples(
            "[[case]]\ninput = '''\na\nb\n'''\npart1 = 3\npart2 = \" 7 \"\n\n\
             [[case]]\ninput = 'b'\npart1 = \"\"\npart2 = '''\n##.\n .#\n'''\n",
        )
        .unwrap();
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].input, "a\nb");
        assert_eq!(cases[0].answer(1), Some("3"));
        assert_eq!(cases[0].answer(2), Some(" 7"));
        assert_eq!(cases[1].name, "case 2");
        assert_eq!(cases[1].answer(1), None);
        assert_eq!(cases[1].answer(2), Some("##.\n .#"));
    }

    #[test]
    fn rejects_unknown_keys() {
        assert!(parse_examples("[[case]]\ninput = 'a'\npart3 = 1\n").is_err());
    }
}
