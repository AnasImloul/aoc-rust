//! Advent of Code 2026, day 2, part 1

use utils::*;
use y2026_day02::{color_index, distance};

fn solve(input: &str) -> impl std::fmt::Display {
    let mut position = 0;
    let mut total = 0;
    for color in input.trim().bytes().map(color_index) {
        total += distance(position, color);
        position = color;
    }
    total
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
        assert_eq!(solve(EXAMPLE).to_string(), "16");
    }
}
