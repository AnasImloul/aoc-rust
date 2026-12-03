# Advent of Code workspace

```
aoc-rust/
├── Cargo.toml        workspace (day crates are picked up by the `20*/*` glob)
├── tool/             the `aoc` CLI
├── utils/            input readers, parsers, Grid/Point, timing
└── 2026/day01/       generated: Cargo.toml, src/main.rs, data/ (examples.toml, input.txt)
```

## Setup

```sh
cargo install --path tool          # installs the `aoc` binary

# session cookie: copy the `session` value from your browser dev tools (Application/Storage > Cookies)
mkdir -p ~/.config/aoc && cat > ~/.config/aoc/session   # paste, Enter, Ctrl-D
# or: export AOC_SESSION=...
export AOC_USER_AGENT="github.com/<you>/<repo> (you@example.com)"   # AoC asks tools to identify themselves
```

Keep the session cookie out of the repo; it is a login credential.

## Usage

```sh
aoc new            # today's puzzle (December only; unlock time is midnight US Eastern)
aoc new 5          # day 5 of the current year
aoc new 5 -y 2025
aoc next 5         # after solving part 1: add part2 to main.rs
aoc run 5 1 --example   # part 1 on the first case of examples.toml that has a part 1 answer
aoc run 5 2             # part 2 on input.txt (release build)
aoc bench 5             # run both parts repeatedly (about 1s each), print min/median/mean/max/stddev
aoc bench 5 2 -n 200    # exactly 200 timed runs of part 2
aoc test 5
aoc fetch 5 --force     # download the input again
```

Existing files are never overwritten. Inputs are cached; nothing is downloaded twice unless you pass `--force`.

## Writing a solution

Each day is one file, `src/main.rs`:

```rust
use utils::*;

day!(parse, part1, part2);

fn parse(input: &str) -> Vec<i64> { parse::parsed(input) }
fn part1(nums: &[i64]) -> i64 { ... }
fn part2(nums: &[i64]) -> i64 { ... }
```

`parse` runs once and each part receives its result. `day!` generates `main` (timing each step) and the example tests.

Everything but the code lives in the day's `data/` folder. Read the puzzle on the site and copy each example into
`data/examples.toml` by hand (`aoc new` creates it with an empty template):

```toml
[[case]]
input = '''
1 2 3
'''
part1 = 6
part2 = "answers can be strings, or multi-line with ''' too"
```

Every part is checked against every case that has a non-empty answer for it, so a case can cover one part only;
add more `[[case]]` blocks for other examples. `aoc run N --example` runs a part on the first case with an answer for it.
While examples run (`--example` or `cargo test`), `use_example()` is true, so a part can use smaller parameters than
the real input needs.

Without the tool: `cargo run -p y2026-day01 -- [part] [--example]`, `cargo test -p y2026-day01`.

## Reading input in a solution

`day!` already reads the input. For helpers inside `parse`, `use utils::*;` gives `parse::lines`,
`parse::parsed::<T>`, `parse::grid`, `parse::paragraphs`, `parse::ints`, `parse::ints_per_line` and
`parse::tokens`. The `read_*` functions and `run(|| ...)` remain available for scripts that don't use `day!`.
