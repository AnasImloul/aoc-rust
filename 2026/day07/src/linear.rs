use crate::frac::Frac;

/// `sum(coefs[var] * var) = rhs`, with the x and y right-hand sides carried together.
/// `coefs` is sorted by variable and never stores zero coefficients.
#[derive(Clone)]
pub struct Row {
    pub coefs: Vec<(usize, Frac)>,
    pub rhs: (Frac, Frac),
}

impl Row {
    pub fn coef(&self, var: usize) -> Option<Frac> {
        let i = self.coefs.binary_search_by_key(&var, |&(v, _)| v).ok()?;
        Some(self.coefs[i].1)
    }

    pub fn divide_by(&mut self, k: Frac) {
        for (_, c) in &mut self.coefs {
            *c = *c / k;
        }
        self.rhs = (self.rhs.0 / k, self.rhs.1 / k);
    }

    /// self -= k * other
    pub fn subtract_multiple(&mut self, k: Frac, other: &Row) {
        let mut merged = Vec::with_capacity(self.coefs.len() + other.coefs.len());
        let (mut a, mut b) = (self.coefs.iter().peekable(), other.coefs.iter().peekable());
        loop {
            let (var, value) = match (a.peek(), b.peek()) {
                (Some(&&(va, ca)), Some(&&(vb, _))) if va < vb => {
                    a.next();
                    (va, ca)
                }
                (Some(&&(va, ca)), Some(&&(vb, cb))) if va == vb => {
                    a.next();
                    b.next();
                    (va, ca - k * cb)
                }
                (_, Some(&&(vb, cb))) => {
                    b.next();
                    (vb, Frac::ZERO - k * cb)
                }
                (Some(&&(va, ca)), None) => {
                    a.next();
                    (va, ca)
                }
                (None, None) => break,
            };
            if !value.is_zero() {
                merged.push((var, value));
            }
        }
        self.coefs = merged;
        self.rhs = (self.rhs.0 - k * other.rhs.0, self.rhs.1 - k * other.rhs.1);
    }
}

/// Incremental Gauss-Jordan elimination. Returns one row per pivot variable,
/// indexed by that variable. Every returned row is fully reduced: it mentions
/// its own pivot and possibly free variables, but never another pivot.
pub fn reduce(rows: impl IntoIterator<Item = Row>, vars: usize) -> Vec<Option<Row>> {
    let mut pivots: Vec<Option<Row>> = vec![None; vars];
    // mentions[v]: pivots whose row may contain v (entries can be stale).
    let mut mentions: Vec<Vec<usize>> = vec![Vec::new(); vars];

    for mut row in rows {
        // Substitute the pivots we already know. Their rows are fully reduced,
        // so a single pass leaves no pivot variable behind.
        while let Some((var, c)) = row
            .coefs
            .iter()
            .copied()
            .find(|&(v, _)| pivots[v].is_some())
        {
            row.subtract_multiple(c, pivots[var].as_ref().unwrap());
        }

        let Some(&(pivot, lead)) = row.coefs.first() else {
            assert!(
                row.rhs == (Frac::ZERO, Frac::ZERO),
                "inconsistent equations"
            );
            continue;
        };
        row.divide_by(lead);

        // Keep earlier rows free of the new pivot.
        for other in std::mem::take(&mut mentions[pivot]) {
            let other_row = pivots[other].as_mut().unwrap();
            if let Some(c) = other_row.coef(pivot) {
                other_row.subtract_multiple(c, &row);
                for &(var, _) in &row.coefs {
                    mentions[var].push(other);
                }
            }
        }
        for &(var, _) in &row.coefs {
            mentions[var].push(pivot);
        }
        pivots[pivot] = Some(row);
    }
    pivots
}
