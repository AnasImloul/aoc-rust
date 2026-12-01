# Advent of Code workspace

```
aoc-rust/
├── Cargo.toml        workspace (day crates are picked up by the `20*/*` glob)
├── tool/             the `aoc` CLI
├── utils/            input readers, parsers, Grid/Point, timing
└── 2026/day01/       generated: Cargo.toml, example.txt, input.txt, puzzle.md, src/bin/part1.rs (part2.rs via `aoc next`)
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
aoc next 5         # after submitting part 1: refresh puzzle.md, create part2.rs
aoc run 5 1 --example   # part 1 on example.txt
aoc run 5 2             # part 2 on input.txt (release build)
aoc test 5
aoc fetch 5 --puzzle --force   # refresh puzzle.md only
```

Existing files are never overwritten. Inputs are cached; nothing is downloaded twice unless you pass `--force`.

## Reading input in a solution

`use utils::*;` then any of: `read_all`, `read_lines`, `read_tokens`, `read_parsed::<T>`,
`read_grid`, `read_paragraphs`, `read_ints`, `read_ints_per_line`. The same parsers exist as
`parse::lines(&str)` etc. for use on the example in tests. `run(|| ...)` prints the answer and timing.
Without the tool: `cargo run -p y2026-day01 --bin y2026-day01-part1 -- --example`.
