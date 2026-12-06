mod graph;
mod part1;
mod part2;
mod unfold;

use graph::parse;
use part1::part1;
use part2::part2;
use utils::*;

day!(parse, part1, part2);
