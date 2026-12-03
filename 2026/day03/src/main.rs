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

fn out_of_bounds(grid: &[&[u8]], pos: (i32, i32)) -> bool {
    pos.0 < 0 || pos.1 < 0 || pos.0 >= grid.len() as i32 || pos.1 >= grid[0].len() as i32
}
fn is_square(grid: &[&[u8]], mut pos: (i32, i32), mut step: (i32, i32)) -> bool {
    for _ in 0..4 {
        if out_of_bounds(grid, pos) || grid[pos.0 as usize][pos.1 as usize] != b'#' {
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

    par_sum(
        n,
        &(|row| {
            iproduct!(0..m, 1..n)
                .filter(|&(col, size)| is_square(data, (row, col), (size, 0)))
                .count()
        }),
    )
}

fn part2(data: &[&[u8]]) -> usize {
    let n = data.len() as i32;
    let m = data[0].len() as i32;

    par_sum(
        n,
        &(|row| {
            iproduct!(0..m, 1..n, 0..m)
                .filter(|&(col, dx, dy)| is_square(data, (row, col), (dx, dy)))
                .count()
        }),
    )
}
