use std::collections::HashMap;
use std::ops::{Div, Mul, Sub};

#[derive(Clone, Copy, PartialEq, Debug)]
struct Q(i128, i128);

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        let g = gcd(n, d).max(1) * d.signum();
        Q(n / g, d / g)
    }
    fn int(n: i128) -> Q {
        Q(n, 1)
    }
    fn is_zero(self) -> bool {
        self.0 == 0
    }
}
impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        Q::new(self.0 * o.1 - o.0 * self.1, self.1 * o.1)
    }
}
impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        Q::new(self.0 * o.0, self.1 * o.1)
    }
}
impl Div for Q {
    type Output = Q;
    fn div(self, o: Q) -> Q {
        Q::new(self.0 * o.1, self.1 * o.0)
    }
}

/// Sparse linear equation: sum(coef * var) = rhs
type Eq = (HashMap<usize, Q>, Q);

fn add_scaled(eq: &mut Eq, other: &Eq, f: Q) {
    // eq -= f * other
    for (&v, &c) in &other.0 {
        let e = eq.0.entry(v).or_insert(Q::int(0));
        *e = *e - f * c;
        if e.is_zero() {
            eq.0.remove(&v);
        }
    }
    eq.1 = eq.1 - f * other.1;
}

/// Gauss-Jordan elimination; returns values of all uniquely determined variables.
fn solve(eqs: Vec<Eq>) -> HashMap<usize, Q> {
    let mut pivots: HashMap<usize, Eq> = HashMap::new();
    for mut eq in eqs {
        let used: Vec<usize> = eq.0.keys().filter(|v| pivots.contains_key(v)).copied().collect();
        for p in used {
            if let Some(&f) = eq.0.get(&p) {
                add_scaled(&mut eq, &pivots[&p], f);
            }
        }
        let Some(&p) = eq.0.keys().next() else {
            assert!(eq.1.is_zero(), "inconsistent instructions");
            continue;
        };
        let f = eq.0[&p];
        for c in eq.0.values_mut() {
            *c = *c / f;
        }
        eq.1 = eq.1 / f;
        for other in pivots.values_mut() {
            if let Some(&g) = other.0.get(&p) {
                add_scaled(other, &eq, g);
            }
        }
        pivots.insert(p, eq);
    }
    pivots
        .into_iter()
        .filter(|(_, eq)| eq.0.len() == 1)
        .map(|(p, eq)| (p, eq.1))
        .collect()
}

fn parse_pair(s: &str) -> (i128, i128) {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim_start_matches('+').parse().unwrap(), y.trim_start_matches('+').parse().unwrap())
}

fn main() {
    let input = include_str!("../../input.txt");
    let mut names: HashMap<&str, usize> = HashMap::new();
    let mut id = |n| {
        let len = names.len();
        *names.entry(n).or_insert(len)
    };
    let mut eqs: [Vec<Eq>; 2] = [vec![], vec![]];
    for line in input.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 4 {
            continue;
        }
        let a = id(w[0]);
        match w[2] {
            "at" => {
                let (x, y) = parse_pair(w[3]);
                for (axis, c) in [(0, x), (1, y)] {
                    eqs[axis].push((HashMap::from([(a, Q::int(1))]), Q::int(c)));
                }
            }
            "between" => {
                let (b, c) = (id(w[3]), id(w[5]));
                for axis in 0..2 {
                    let mut m = HashMap::from([(a, Q::int(2))]);
                    *m.entry(b).or_insert(Q::int(0)) = m.get(&b).copied().unwrap_or(Q::int(0)) - Q::int(1);
                    *m.entry(c).or_insert(Q::int(0)) = m.get(&c).copied().unwrap_or(Q::int(0)) - Q::int(1);
                    m.retain(|_, v| !v.is_zero());
                    eqs[axis].push((m, Q::int(0)));
                }
            }
            _ => {
                let b = id(w[4]);
                let (dx, dy) = parse_pair(w[2]);
                for (axis, d) in [(0, dx), (1, dy)] {
                    let mut m = HashMap::from([(a, Q::int(1))]);
                    *m.entry(b).or_insert(Q::int(0)) = m.get(&b).copied().unwrap_or(Q::int(0)) - Q::int(1);
                    m.retain(|_, v| !v.is_zero());
                    eqs[axis].push((m, Q::int(d)));
                }
            }
        }
    }
    let [ex, ey] = eqs;
    let (sx, sy) = (solve(ex), solve(ey));
    let show = |n: &str| {
        let v = names[n];
        let fmt = |q: Option<&Q>| match q {
            Some(Q(n, 1)) => n.to_string(),
            Some(Q(n, d)) => format!("{n}/{d}"),
            None => "?".to_string(),
        };
        println!("{n}: {},{}", fmt(sx.get(&v)), fmt(sy.get(&v)));
    };
    show("SHOVEL");
    show("X");
}
