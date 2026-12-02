use utils::*;

day!(parse, part1, part2);

const COLORS: usize = 6;

fn parse(input: &str) -> Vec<usize> {
    input.trim().bytes().map(color_index).collect()
}

fn part1(colors: &[usize]) -> usize {
    let mut position = 0;
    let mut total = 0;
    for &color in colors {
        total += distance(position, color);
        position = color;
    }
    total
}

fn part2(colors: &[usize]) -> usize {
    let mut counts = [0; COLORS];
    for &color in colors {
        counts[color] += 1;
    }
    let mut position = 0;
    let mut total = 0;
    for _ in 0..colors.len() {
        let color = furthest_color(&counts, position);
        total += distance(position, color);
        counts[color] -= 1;
        position = color;
    }
    total
}

fn color_index(color: u8) -> usize {
    b"roygbv"
        .iter()
        .position(|&c| c == color)
        .unwrap_or_else(|| panic!("invalid color: {}", color as char))
}

fn distance(from: usize, to: usize) -> usize {
    match (to + COLORS - from) % COLORS {
        0 => COLORS,
        d => d,
    }
}

fn furthest_color(counts: &[usize; COLORS], position: usize) -> usize {
    (1..=COLORS)
        .rev()
        .map(|d| (position + d) % COLORS)
        .find(|&color| counts[color] > 0)
        .expect("no instructions left")
}
