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
use std::{
    collections::BTreeMap,
    fmt::Display,
    fs,
    path::Path,
    time::{Duration, Instant},
};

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
            let mut answers: Vec<String> = Vec::new();
            if cli.bench {
                $crate::bench_header();
            }
            let shared = (!cli.example).then(|| {
                if cli.bench {
                    $crate::bench("parse", cli.iterations, || $parse(&input));
                    $parse(&input)
                } else {
                    $crate::timed("parse", || $parse(&input))
                }
            });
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
                    if cli.bench {
                        let answer = $crate::bench(&format!("part {}", $n), cli.iterations, || $part(data));
                        answers.push(format!("part {}: {answer}", $n));
                    } else {
                        $crate::report($n, || $part(data));
                    }
                }
            )+
            for answer in answers {
                println!("{answer}");
            }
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
    pub bench: bool,
    pub iterations: Option<usize>,
    part: Option<u8>,
}

impl Cli {
    /// Reads `[part] [--example] [--bench] [--iterations=N]`; exits with a message if the part
    /// isn't one of `parts`.
    pub fn from_env(parts: &[u8]) -> Self {
        let part = std::env::args().skip(1).find_map(|a| a.parse::<u8>().ok());
        if let Some(p) = part.filter(|p| !parts.contains(p)) {
            eprintln!("error: part {p} is not defined in this day (defined: {parts:?})");
            std::process::exit(2);
        }
        let iterations = std::env::args()
            .find_map(|a| a.strip_prefix("--iterations=").map(str::to_owned))
            .map(|n| match n.parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => {
                    eprintln!("error: --iterations must be a positive integer, got {n:?}");
                    std::process::exit(2);
                }
            });
        Cli {
            example: use_example(),
            bench: std::env::args().any(|a| a == "--bench"),
            iterations,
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

const BENCH_BUDGET: Duration = Duration::from_secs(1);
const BENCH_MIN_RUNS: usize = 10;
const BENCH_MAX_RUNS: usize = 100_000;
const WARMUP_BUDGET: Duration = Duration::from_millis(100);
const WARMUP_MAX_RUNS: usize = 3;

struct Style(bool);

impl Style {
    fn detect() -> Self {
        use std::io::IsTerminal;
        Style(std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none())
    }

    fn wrap(&self, code: &str, text: &str) -> String {
        if self.0 {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn bold(&self, text: &str) -> String {
        self.wrap("1", text)
    }

    fn dim(&self, text: &str) -> String {
        self.wrap("2", text)
    }
}

/// Prints the column titles for the rows that `bench` prints.
pub fn bench_header() {
    let style = Style::detect();
    let titles = ["runs", "min", "median", "mean", "max", "stddev"];
    let widths = [7, 9, 9, 9, 9, 9];
    let mut line = format!("{:<7}", "");
    let mut width = 7;
    for (title, w) in titles.iter().zip(widths) {
        line.push_str(&format!("  {title:>w$}"));
        width += 2 + w;
    }
    eprintln!("{}", style.dim(&line));
    eprintln!("{}", style.dim(&"─".repeat(width)));
}

/// Runs `f` repeatedly and prints one table row (runs, min, median, mean, max, stddev) to
/// stderr. With `iterations` it does exactly that many timed runs, otherwise it keeps going
/// for about a second (at least 10 runs). Returns the value of the last run.
pub fn bench<T>(label: &str, iterations: Option<usize>, mut f: impl FnMut() -> T) -> T {
    let warmup = Instant::now();
    let mut warmup_runs = 0;
    while warmup_runs == 0 || (warmup_runs < WARMUP_MAX_RUNS && warmup.elapsed() < WARMUP_BUDGET) {
        std::hint::black_box(f());
        warmup_runs += 1;
    }

    let mut samples = Vec::new();
    let start = Instant::now();
    let value = loop {
        let run = Instant::now();
        let value = std::hint::black_box(f());
        samples.push(run.elapsed());
        let done = match iterations {
            Some(n) => samples.len() >= n,
            None => {
                samples.len() >= BENCH_MAX_RUNS
                    || (samples.len() >= BENCH_MIN_RUNS && start.elapsed() >= BENCH_BUDGET)
            }
        };
        if done {
            break value;
        }
    };

    samples.sort_unstable();
    let secs: Vec<f64> = samples.iter().map(Duration::as_secs_f64).collect();
    let n = secs.len();
    let mean = secs.iter().sum::<f64>() / n as f64;
    let variance = secs.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64;
    let median = if n % 2 == 1 {
        samples[n / 2]
    } else {
        (samples[n / 2 - 1] + samples[n / 2]) / 2
    };
    let style = Style::detect();
    let cell = |d: Duration| format!("{:>9}", format!("{d:.2?}"));
    eprintln!(
        "{}  {}  {}  {}  {}  {}  {}",
        style.bold(&format!("{label:<7}")),
        style.dim(&format!("{n:>7}")),
        style.dim(&cell(samples[0])),
        style.bold(&cell(median)),
        cell(Duration::from_secs_f64(mean)),
        style.dim(&cell(samples[n - 1])),
        style.dim(&cell(Duration::from_secs_f64(variance.sqrt()))),
    );
    value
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
