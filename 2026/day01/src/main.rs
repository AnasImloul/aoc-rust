use utils::*;

day!(parse, part1, part2);

const PICKED: usize = 3;
/// Values must lie in 0..VALUES.
const VALUES: usize = 1000;

type Pair = (usize, u32);

/// (value, count) pairs ordered from least to most frequent, then by value.
/// Only the first `len` slots are in use.
struct Frequencies {
    pairs: [Pair; VALUES],
    len: usize,
}

impl Frequencies {
    fn sorted(&self) -> &[Pair] {
        &self.pairs[..self.len]
    }
}

fn parse(input: &str) -> Frequencies {
    let mut counts = [0u32; VALUES];
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let value: usize = line
            .parse()
            .unwrap_or_else(|e| panic!("bad number {line:?}: {e}"));
        assert!(value < VALUES, "{value} is outside 0..{VALUES}");
        counts[value] += 1;
    }

    let mut pairs = [(0, 0); VALUES];
    let mut len = 0;
    for (value, &count) in counts.iter().enumerate().filter(|&(_, &c)| c > 0) {
        pairs[len] = (value, count);
        len += 1;
    }
    pairs[..len].sort_unstable_by_key(|&(value, count)| (count, value));

    Frequencies { pairs, len }
}

fn product(pairs: &[Pair]) -> i64 {
    pairs.iter().map(|&(value, _)| value as i64).product()
}

fn part1(frequencies: &Frequencies) -> i64 {
    let sorted = frequencies.sorted();
    product(&sorted[sorted.len() - PICKED..])
}

fn part2(frequencies: &Frequencies) -> i64 {
    product(&frequencies.sorted()[..PICKED])
}
