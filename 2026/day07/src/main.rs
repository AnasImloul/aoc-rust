use utils::*;

mod frac;
mod linear;
mod parse;
mod system;

use system::System;

day!(parse, part1, part2);

fn parse(input: &str) -> System {
    System::new(&parse::parse_equations(input))
}

fn part1(system: &System) -> String {
    let (x, y) = system.solve("SHOVEL");
    format!("{x},{y}")
}
fn part2(system: &System) -> String {
    let (x, y) = system.solve("X");
    format!("{x},{y}")
}
