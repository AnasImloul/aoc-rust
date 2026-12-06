use utils::*;

day!(parse, part1, part2);

const LIMIT: i64 = 10_000;
const SIZE: usize = LIMIT as usize;

#[derive(Debug, Clone, PartialEq)]
enum Operation {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

impl Operation {
    #[inline]
    fn apply(&self, x: i64) -> i64 {
        let value = match self {
            Operation::Append(v) => x * 10 + v,
            Operation::Multiply(v) => x * v,
            Operation::Divide(v) => x / v,
            Operation::Replace(from, to) => replace(x, *from, *to),
            Operation::Octal => octal(x),
            Operation::Backspace => x / 10,
        };
        safe(value, x)
    }

    fn from_token(tok: &str) -> Operation {
        match tok {
            "oct" => Operation::Octal,
            "bksp" => Operation::Backspace,
            _ => {
                if let Some(n) = tok.strip_prefix('*') {
                    Operation::Multiply(n.parse().unwrap())
                } else if let Some(n) = tok.strip_prefix('/') {
                    Operation::Divide(n.parse().unwrap())
                } else if let Some((from, to)) = tok.split_once("->") {
                    Operation::Replace(from.parse().unwrap(), to.parse().unwrap())
                } else {
                    Operation::Append(tok.parse().unwrap_or_else(|_| panic!("bad token: {tok}")))
                }
            }
        }
    }
}

#[inline]
fn safe(value: i64, x: i64) -> i64 {
    if (0..LIMIT).contains(&value) {
        value
    } else {
        x
    }
}

#[inline]
fn replace(mut x: i64, from: i64, to: i64) -> i64 {
    let (mut out, mut mul) = (0, 1);
    loop {
        let d = x % 10;
        out += (if d == from { to } else { d }) * mul;
        mul *= 10;
        x /= 10;
        if x == 0 {
            break;
        }
    }
    out
}

#[inline]
fn octal(mut x: i64) -> i64 {
    let (mut out, mut mul) = (0, 1);
    while x > 0 {
        out += (x & 7) * mul;
        mul *= 10;
        x >>= 3;
    }
    out
}

fn parse(input: &str) -> Vec<Operation> {
    input
        .split(']')
        .filter_map(|s| s.trim().strip_prefix('['))
        .map(|tok| Operation::from_token(tok.trim()))
        .collect()
}

#[inline]
fn expand(x: usize, data: &[Operation], seen: &mut [bool; SIZE], out: &mut Vec<usize>) {
    for op in data {
        let y = op.apply(x as i64) as usize;
        if !seen[y] {
            seen[y] = true;
            out.push(y);
        }
    }
}

fn part1(data: &[Operation]) -> i64 {
    let mut layer = vec![0usize];

    for _ in 0..3 {
        let mut seen = [false; SIZE];
        let mut next = Vec::with_capacity(layer.len() * data.len());
        for &x in &layer {
            expand(x, data, &mut seen, &mut next);
        }
        layer = next;
    }

    layer.iter().map(|&v| v as i64).sum()
}
fn part2(data: &[Operation]) -> i64 {
    let mut seen = [false; SIZE];
    let mut stack = Vec::with_capacity(SIZE);
    seen[0] = true;
    stack.push(0usize);

    while let Some(x) = stack.pop() {
        expand(x, data, &mut seen, &mut stack);
    }

    seen.iter()
        .enumerate()
        .filter(|(_, &s)| s)
        .map(|(i, _)| i as i64)
        .sum()
}
