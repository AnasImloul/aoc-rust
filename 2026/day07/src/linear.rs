use crate::frac::Frac;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Row {
    pub coefs: BTreeMap<usize, Frac>,
    pub rhs: (Frac, Frac),
}

impl Row {
    pub fn divide_by(&mut self, k: Frac) {
        for c in self.coefs.values_mut() {
            *c = *c / k;
        }
        self.rhs = (self.rhs.0 / k, self.rhs.1 / k);
    }

    /// self -= k * other
    pub fn subtract_multiple(&mut self, k: Frac, other: &Row) {
        for (&var, &c) in &other.coefs {
            let updated = self.coefs.get(&var).copied().unwrap_or(Frac::ZERO) - k * c;
            if updated.is_zero() {
                self.coefs.remove(&var);
            } else {
                self.coefs.insert(var, updated);
            }
        }
        self.rhs = (self.rhs.0 - k * other.rhs.0, self.rhs.1 - k * other.rhs.1);
    }
}

pub fn reduce(rows: impl IntoIterator<Item = Row>, vars: usize) -> Vec<Option<Row>> {
    let mut pivots: Vec<Option<Row>> = vec![None; vars];
    let mut mentions: Vec<Vec<usize>> = vec![Vec::new(); vars];

    for mut row in rows {
        let known: Vec<usize> = row.coefs.keys().filter(|&&v| pivots[v].is_some()).copied().collect();
        for var in known {
            row.subtract_multiple(row.coefs[&var], pivots[var].as_ref().unwrap());
        }

        let Some((&pivot, &lead)) = row.coefs.iter().next() else {
            assert!(row.rhs == (Frac::ZERO, Frac::ZERO), "inconsistent equations");
            continue;
        };
        row.divide_by(lead);

        for other in std::mem::take(&mut mentions[pivot]) {
            let other_row = pivots[other].as_mut().unwrap();
            if let Some(&c) = other_row.coefs.get(&pivot) {
                other_row.subtract_multiple(c, &row);
                for &var in row.coefs.keys() {
                    mentions[var].push(other);
                }
            }
        }
        for &var in row.coefs.keys() {
            mentions[var].push(pivot);
        }
        pivots[pivot] = Some(row);
    }
    pivots
}
