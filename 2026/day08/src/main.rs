use utils::*;

day!(parse, part1, part2);

const PART2_OFFSET: usize = 100_000_000_000_000;

// Largest step for which `step * (step + 1)` cannot overflow a usize.
const MAX_STEP: usize = 1 << (usize::BITS / 2 - 1);

#[derive(Debug)]
struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse(input: &str) -> Input {
    // Tokens: "Seed:" <seed> "Password" "start:" <start> "Password" "length:" <length>
    let tokens = parse::tokens(input);
    Input {
        seed: tokens[1].to_string(),
        password_start: tokens[4].parse().unwrap(),
        password_length: tokens[7].parse().unwrap(),
    }
}

fn length_at(seed_len: usize, step: usize) -> usize {
    seed_len + step * (step + 1) / 2
}

/// Smallest step whose cumulative length reaches the 1-based position `pos`.
fn step_containing(seed_len: usize, pos: usize) -> usize {
    let mut low = 0;
    let mut high = MAX_STEP;

    while low < high {
        let mid = low + (high - low) / 2;
        if length_at(seed_len, mid) < pos {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    low
}

/// Character at the 1-based position `pos` of the infinitely extended seed.
fn char_at(seed: &str, pos: usize) -> char {
    if pos <= seed.len() {
        return seed.as_bytes()[pos - 1] as char;
    }

    let step = step_containing(seed.len(), pos);
    let block_start = length_at(seed.len(), step - 1) + 1;

    // The block added at `step` mirrors an earlier position.
    char_at(seed, 2 * step - (pos - block_start + 1))
}

fn password(data: &Input, offset: usize) -> String {
    (0..data.password_length)
        .map(|i| char_at(&data.seed, data.password_start + offset + i))
        .collect()
}

fn part1(data: &Input) -> String {
    password(data, 0)
}

fn part2(data: &Input) -> String {
    password(data, PART2_OFFSET)
}
