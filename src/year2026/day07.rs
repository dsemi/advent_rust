use crate::utils::parsers::*;
use crate::utils::*;
use hashbrown::HashMap;
use num_rational::Rational32;

const ZERO: C<Rational32> = C(Rational32::ZERO, Rational32::ZERO);
const ONE: C<Rational32> = C(Rational32::ONE, Rational32::ZERO);
const TWO: C<Rational32> = C(Rational32::new_raw(2, 1), Rational32::ZERO);
const Z: &str = "Z";

fn r(c: C<i32>) -> C<Rational32> {
    C(c.0.into(), c.1.into())
}

fn instr<'a>(i: &mut &'a str) -> Result<VecMap<&'a str, C<Rational32>>> {
    alt((
        (alpha1, " is at", c(i32)).map(|(a, _, p)| vec![(a, ONE), (Z, r(p))]),
        (alpha1, " is", c(i32), "from ", alpha1)
            .map(|(a, _, p, _, b)| vec![(a, ONE), (b, -ONE), (Z, r(p))]),
        (alpha1, " is between ", alpha1, " and ", alpha1)
            .map(|(a, _, b, _, c)| vec![(a, TWO), (b, -ONE), (c, -ONE), (Z, ZERO)]),
        alpha1.map(|a| vec![(a, -ONE)]),
    ))
    .parse_next(i)
    .map(VecMap::from)
}

fn assign_and_return<T: Copy>(x: &mut T, v: T) -> T {
    *x = v;
    v
}

fn solve(input: &str, k: &str) -> (i32, i32) {
    let mut pm = HashMap::new();
    let mut oe = VecMap::new();
    for line in input.lines().chain([k]) {
        let mut e = instr.read(line);
        let mut p = "";
        while assign_and_return(&mut p, e.keys().next().unwrap_or(&Z)) < Z {
            let f = pm.entry(p).or_insert_with(|| e.clone());
            e = merge_sorted(e.keys(), f.keys())
                .filter(|&&q| q != p)
                .filter_map(|&q| {
                    let v = *e.get(q).unwrap_or(&ZERO) - *f.get(q).unwrap_or(&ZERO) * e[p] / f[p];
                    (v != ZERO).then_some((q, v))
                })
                .collect();
        }
        oe = e;
    }
    let C(x, y) = oe[Z];
    (x.to_integer(), y.to_integer())
}

pub fn part1(input: &str) -> (i32, i32) {
    solve(input, "SHOVEL")
}

pub fn part2(input: &str) -> (i32, i32) {
    solve(input, "X")
}
