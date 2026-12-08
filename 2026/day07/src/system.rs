use crate::frac::Frac;
use crate::linear::{reduce, Row};
use crate::parse::Equation;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// FNV-1a: names are short, so this beats the default SipHash.
#[derive(Default)]
struct Fnv(u64);

impl Hasher for Fnv {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type Index<'a> = HashMap<&'a str, usize, BuildHasherDefault<Fnv>>;

/// The fully reduced system of equations, ready to answer position queries.
pub struct System {
    names: Vec<String>,
    pivots: Vec<Option<Row>>,
}

impl System {
    pub fn new(equations: &[Equation]) -> System {
        let index = variable_indices(equations);
        let mut rows: Vec<Row> = equations.iter().map(|e| to_row(e, &index)).collect();
        rows.sort_by_key(|r| r.coefs.len());
        let pivots = reduce(rows, index.len());

        let mut names = vec![String::new(); index.len()];
        for (name, i) in index {
            names[i] = name.to_string();
        }
        System { names, pivots }
    }

    /// Position of `name`, panicking if the equations don't pin it down.
    pub fn solve(&self, name: &str) -> (i64, i64) {
        let target = self
            .names
            .iter()
            .position(|n| n == name)
            .unwrap_or_else(|| panic!("{name} not in input"));
        let row = self.pivots[target]
            .as_ref()
            .unwrap_or_else(|| panic!("{name} is not determined"));
        assert_eq!(row.coefs.len(), 1, "{name} depends on undetermined names");
        let (x, y) = row.rhs;
        assert!(x.d == 1 && y.d == 1, "{name} is not at integer coordinates");
        (x.n, y.n)
    }
}

fn variable_indices<'a>(equations: &[Equation<'a>]) -> Index<'a> {
    let mut index = Index::default();
    for &(name, _) in equations.iter().flat_map(|e| &e.terms) {
        let next = index.len();
        index.entry(name).or_insert(next);
    }
    index
}

fn to_row(equation: &Equation, index: &Index) -> Row {
    let mut coefs: Vec<(usize, Frac)> = Vec::new();
    for &(name, c) in &equation.terms {
        let var = index[name];
        match coefs.iter_mut().find(|(v, _)| *v == var) {
            Some((_, existing)) => *existing = Frac::int(existing.n + c),
            None => coefs.push((var, Frac::int(c))),
        }
    }
    coefs.retain(|(_, c)| !c.is_zero());
    coefs.sort_by_key(|&(v, _)| v);
    Row {
        coefs,
        rhs: (Frac::int(equation.rhs.0), Frac::int(equation.rhs.1)),
    }
}
