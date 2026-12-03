use utils::*;

day!(parse, part1, part2);

fn parse(input: &str) -> Vec<&[u8]> {
    input.lines().map(str::as_bytes).collect()
}

fn apply(pos: (i32, i32), step: (i32, i32)) -> (i32, i32) {
    (pos.0 + step.0, pos.1 + step.1)
}

fn rotate(step: (i32, i32)) -> (i32, i32) {
    (-step.1, step.0)
}

fn is_square(grid: &[&[u8]], mut pos: (i32, i32), mut step: (i32, i32)) -> bool {
    for _ in 0..4 {
        if grid[pos.0 as usize][pos.1 as usize] != b'#' {
            return false;
        }

        pos = apply(pos, step);
        step = rotate(step);
    }

    true
}

fn par_sum(n: i32, per_row: &(impl Fn(i32) -> usize + Sync)) -> usize {
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());

    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                scope.spawn(move || (t as i32..n).step_by(threads).map(per_row).sum::<usize>())
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn part1(data: &[&[u8]]) -> usize {
    let n = data.len() as i32;
    let m = data[0].len() as i32;

    par_sum(n, &|row| {
        let mut count = 0;
        for col in 0..m {
            if data[row as usize][col as usize] != b'#' {
                continue;
            }
            for size in 1..(n - row).min(m - col) {
                count += is_square(data, (row, col), (size, 0)) as usize;
            }
        }
        count
    })
}

fn part2(data: &[&[u8]]) -> usize {
    let n = data.len() as i32;
    let m = data[0].len() as i32;

    par_sum(n, &|row| {
        let mut count = 0;
        for col in 0..m {
            if data[row as usize][col as usize] != b'#' {
                continue;
            }
            for dx in 1..(n - row).min(m - col) {
                for dy in 0..=row.min(m - col - dx - 1) {
                    count += is_square(data, (row, col), (dx, dy)) as usize;
                }
            }
        }
        count
    })
}
