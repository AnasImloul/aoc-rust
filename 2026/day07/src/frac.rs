use std::ops::{Div, Mul, Sub};

#[derive(Clone, Copy, PartialEq)]
pub struct Frac {
    pub n: i128,
    pub d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    pub const ZERO: Frac = Frac { n: 0, d: 1 };

    pub fn new(n: i128, d: i128) -> Frac {
        let g = gcd(n, d).max(1);
        let sign = d.signum();
        Frac { n: sign * n / g, d: sign * d / g }
    }

    pub fn int(n: i128) -> Frac {
        Frac { n, d: 1 }
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        if self.d == 1 && o.d == 1 {
            return Frac::int(self.n.checked_mul(o.n).expect("overflow"));
        }
        Frac::new(self.n.checked_mul(o.n).expect("overflow"), self.d.checked_mul(o.d).expect("overflow"))
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        self * Frac::new(o.d, o.n)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        if self.d == 1 && o.d == 1 {
            return Frac::int(self.n.checked_sub(o.n).expect("overflow"));
        }
        let n = (self.n.checked_mul(o.d))
            .zip(o.n.checked_mul(self.d))
            .and_then(|(a, b)| a.checked_sub(b))
            .expect("overflow");
        Frac::new(n, self.d.checked_mul(o.d).expect("overflow"))
    }
}
