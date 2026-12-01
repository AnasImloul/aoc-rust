//! Parsers that work on a `&str`, so they are also usable on the example in tests.

use std::{fmt::Debug, str::FromStr};

pub fn lines(s: &str) -> Vec<String> {
    s.lines().map(String::from).collect()
}

pub fn tokens(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

pub fn parsed<T: FromStr>(s: &str) -> Vec<T>
where
    T::Err: Debug,
{
    s.lines()
        .enumerate()
        .map(|(i, l)| {
            l.trim()
                .parse::<T>()
                .unwrap_or_else(|e| panic!("line {}: cannot parse {l:?}: {e:?}", i + 1))
        })
        .collect()
}

pub fn grid(s: &str) -> Vec<Vec<char>> {
    s.lines().map(|l| l.chars().collect()).collect()
}

pub fn paragraphs(s: &str) -> Vec<Vec<String>> {
    s.replace("\r\n", "\n")
        .split("\n\n")
        .map(|block| block.lines().map(String::from).collect::<Vec<_>>())
        .filter(|block| !block.is_empty())
        .collect()
}

/// All integers in `s`. A `-` counts as a sign unless it directly follows a digit,
/// so `"11-22"` gives `[11, 22]` while `"x=-5"` gives `[-5]`.
/// Panics if a number does not fit in `i64`.
pub fn ints(s: &str) -> Vec<i64> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let negative = i > 0 && b[i - 1] == b'-' && !(i > 1 && b[i - 2].is_ascii_digit());
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let n: i64 = s[start..i]
                .parse()
                .unwrap_or_else(|e| panic!("integer {:?} does not fit in i64: {e}", &s[start..i]));
            out.push(if negative { -n } else { n });
        } else {
            i += 1;
        }
    }
    out
}

pub fn ints_per_line(s: &str) -> Vec<Vec<i64>> {
    s.lines().map(ints).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_handle_signs_and_ranges() {
        assert_eq!(ints("11-22,95-115"), vec![11, 22, 95, 115]);
        assert_eq!(ints("x=-5, y=3"), vec![-5, 3]);
        assert_eq!(ints("a -5"), vec![-5]);
        assert_eq!(ints("no numbers"), Vec::<i64>::new());
    }

    #[test]
    fn paragraphs_split_on_blank_lines() {
        let p = paragraphs("a\nb\n\nc\n\n\nd");
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], vec!["a", "b"]);
    }

    #[test]
    fn parsed_per_line() {
        assert_eq!(parsed::<u32>("1\n2\n3"), vec![1, 2, 3]);
    }

    #[test]
    fn tokens_split_on_any_whitespace() {
        assert_eq!(tokens("a  b\nc"), vec!["a", "b", "c"]);
    }
}
