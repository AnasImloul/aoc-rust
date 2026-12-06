mod graph;
mod grid;
mod part1;
mod part2;

use graph::Graph;
use grid::Grid;
use part1::part1;
use part2::part2;
use utils::*;

day!(parse, part1, part2);

fn parse(input: &str) -> Grid {
    Grid::from_graph(&Graph::parse(input))
}
