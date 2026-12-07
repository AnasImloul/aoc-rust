use std::collections::{BTreeMap, HashMap};
use utils::*;

mod frac;
mod linear;
mod parse;

use frac::Frac;
use linear::{reduce, Row};
use parse::{parse, Equation};

day!(parse, part1, part2);

fn variable_indices(equations: &[Equation]) -> HashMap<&str, usize> {
    let mut index = HashMap::new();
    for (name, _) in equations.iter().flat_map(|e| &e.terms) {
        let next = index.len();
        index.entry(name.as_str()).or_insert(next);
    }
    index
}

fn to_row(equation: &Equation, index: &HashMap<&str, usize>) -> Row {
    let mut coefs = BTreeMap::new();
    for (name, c) in &equation.terms {
        let entry = coefs.entry(index[name.as_str()]).or_insert(Frac::ZERO);
        *entry = Frac::new(entry.n + c, 1);
    }
    coefs.retain(|_, c| !c.is_zero());
    Row { coefs, rhs: (Frac::int(equation.rhs.0), Frac::int(equation.rhs.1)) }
}

fn locate(equations: &[Equation], name: &str) -> String {
    let index = variable_indices(equations);
    let target = *index.get(name).unwrap_or_else(|| panic!("{name} not in input"));

    let mut rows: Vec<Row> = equations.iter().map(|e| to_row(e, &index)).collect();
    rows.sort_by_key(|r| r.coefs.len());
    let solved = reduce(rows, index.len());

    let row = solved[target].as_ref().unwrap_or_else(|| panic!("{name} is not determined"));
    assert_eq!(row.coefs.len(), 1, "{name} depends on undetermined names");
    let (x, y) = row.rhs;
    assert!(x.d == 1 && y.d == 1, "{name} is not at integer coordinates");
    format!("{},{}", x.n, y.n)
}

fn part1(data: &Vec<Equation>) -> String {
    locate(data, "SHOVEL")
}
fn part2(data: &Vec<Equation>) -> String {
    locate(data, "X")
}
