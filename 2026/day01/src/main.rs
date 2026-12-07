use utils::*;

day!(parse, part1, part2);

const PICKED: usize = 3;
/// Values must lie in 0..VALUES.
const VALUES: usize = 1000;
/// No value may occur more than MAX_COUNT times.
const MAX_COUNT: usize = 255;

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
    sort_by_frequency(&count_values(input))
}

/// Counting sort on the values: counts[v] is how often v occurs.
fn count_values(input: &str) -> [u32; VALUES] {
    let mut counts = [0u32; VALUES];
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let value: usize = line.parse().unwrap_or_else(|e| panic!("bad number {line:?}: {e}"));
        assert!(value < VALUES, "{value} is outside 0..{VALUES}");
        counts[value] += 1;
        assert!(counts[value] as usize <= MAX_COUNT, "{value} occurs more than {MAX_COUNT} times");
    }
    counts
}

/// Stable counting sort on the counts, so equal counts stay in value order.
fn sort_by_frequency(counts: &[u32; VALUES]) -> Frequencies {
    // next_slot[c]: where the next pair with count c goes.
    let mut next_slot = [0usize; MAX_COUNT + 2];
    for &count in counts.iter().filter(|&&c| c > 0) {
        next_slot[count as usize + 1] += 1;
    }
    for c in 1..next_slot.len() {
        next_slot[c] += next_slot[c - 1];
    }

    let mut pairs = [(0, 0); VALUES];
    for (value, &count) in counts.iter().enumerate().filter(|&(_, &c)| c > 0) {
        let slot = &mut next_slot[count as usize];
        pairs[*slot] = (value, count);
        *slot += 1;
    }
    Frequencies { pairs, len: next_slot[MAX_COUNT + 1] }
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
