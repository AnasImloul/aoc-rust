//! Advent of Code 2026, day 1, part 2

use utils::*;
use y2026_day01::{product_by_frequency, Frequency};

fn solve(input: &str) -> impl std::fmt::Display {
    product_by_frequency(&parse::parsed::<i64>(input), 3, Frequency::Least)
}

fn main() {
    run(|| solve(&read_all()));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../example.txt");

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE).to_string(), "193050");
    }
}
