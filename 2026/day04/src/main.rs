use utils::*;

day!(parse, part1, part2);

fn parse(input: &str) -> Vec<&[u8]> {
    input.lines().map(str::as_bytes).collect()
}

fn is_repeatable(input: &[u8], length: usize) -> bool {
    for start in 0..length {
        let mut expected = b'?';
        for &byte in input[start..].iter().step_by(length) {
            if byte == b'?' {
                continue;
            }
            if expected == b'?' {
                expected = byte;
            } else if expected != byte {
                return false;
            }
        }
    }

    true
}
fn minimum_printing_cost(input: &[u8]) -> usize {
    for length in 1..input.len() {
        if is_repeatable(input, length) {
            return length;
        }
    }
    input.len()
}

fn part1(data: &[&[u8]]) -> usize {
    data.iter().map(|&line| minimum_printing_cost(line)).sum()
}
fn part2(data: &[&[u8]]) -> usize {
    minimum_printing_cost(&data.concat())
}
