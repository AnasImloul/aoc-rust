//! Advent of Code 2026, day 2, part 2

use utils::*;
use y2026_day02::{color_index, distance, COLORS};

fn count_by_color(program: &str) -> [usize; COLORS] {
    let mut counts = [0; COLORS];
    for color in program.bytes().map(color_index) {
        counts[color] += 1;
    }
    counts
}

fn furthest_color(counts: &[usize; COLORS], position: usize) -> usize {
    (1..=COLORS)
        .rev()
        .map(|d| (position + d) % COLORS)
        .find(|&color| counts[color] > 0)
        .expect("no instructions left")
}

fn solve(input: &str) -> impl std::fmt::Display {
    let mut counts = count_by_color(input.trim());
    let mut position = 0;
    let mut total = 0;
    for _ in 0..counts.iter().sum::<usize>() {
        let color = furthest_color(&counts, position);
        total += distance(position, color);
        counts[color] -= 1;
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
        assert_eq!(solve(EXAMPLE).to_string(), "32");
    }
}
