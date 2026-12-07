use regex::{Captures, Regex};
use std::sync::LazyLock;

pub struct Equation {
    pub terms: Vec<(String, i128)>,
    pub rhs: (i128, i128),
}

static ABSOLUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<name>\w+) is at (?P<x>[+-]?\d+),(?P<y>[+-]?\d+)$").unwrap()
});
static RELATIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<name>\w+) is (?P<x>[+-]?\d+),(?P<y>[+-]?\d+) from (?P<reference>\w+)$")
        .unwrap()
});
static BETWEEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<name>\w+) is between (?P<first>\w+) and (?P<second>\w+)$").unwrap()
});

fn num(c: &Captures, key: &str) -> i128 {
    c[key].parse().unwrap_or_else(|e| panic!("bad {key}: {e}"))
}

fn parse_line(s: &str) -> Equation {
    let s = s.trim();

    if let Some(c) = ABSOLUTE.captures(s) {
        return Equation {
            terms: vec![(c["name"].to_string(), 1)],
            rhs: (num(&c, "x"), num(&c, "y")),
        };
    }
    if let Some(c) = RELATIVE.captures(s) {
        return Equation {
            terms: vec![(c["name"].to_string(), 1), (c["reference"].to_string(), -1)],
            rhs: (num(&c, "x"), num(&c, "y")),
        };
    }
    if let Some(c) = BETWEEN.captures(s) {
        // 2 * name - first - second = 0
        return Equation {
            terms: vec![
                (c["name"].to_string(), 2),
                (c["first"].to_string(), -1),
                (c["second"].to_string(), -1),
            ],
            rhs: (0, 0),
        };
    }
    panic!("unrecognized instruction: {s:?}");
}

pub fn parse(input: &str) -> Vec<Equation> {
    input.lines().filter(|l| !l.trim().is_empty()).map(parse_line).collect()
}
