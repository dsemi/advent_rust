use crate::utils::parsers::*;
use std::cmp::Ordering;

enum Op {
    Add,
    Sub,
}

struct Instr {
    op: Op,
    x: i64,
    ord: Option<(Ordering, i64)>,
}

fn instr(i: &mut &str) -> Result<Instr> {
    "acc = ".parse_next(i)?;
    let (op, x) = alt((
        ("acc + ", i64).map(|(_, x)| (Op::Add, x)),
        (i64, " - acc").map(|(x, _)| (Op::Sub, x)),
    ))
    .parse_next(i)?;
    let ord = opt(alt((
        (" if acc > ", i64).map(|(_, y)| (Ordering::Greater, y)),
        (" if acc < ", i64).map(|(_, y)| (Ordering::Less, y)),
    )))
    .parse_next(i)?;
    Ok(Instr { op, x, ord })
}

fn apply(acc: i64, instr: Instr) -> i64 {
    match (instr.op, instr.ord) {
        (_, Some((ord, y))) if acc.cmp(&y) != ord => acc,
        (Op::Add, _) => acc + instr.x,
        (Op::Sub, _) => instr.x - acc,
    }
}

pub fn part1(input: &str) -> i64 {
    input.lines().fold(2026, |acc, line| apply(acc, instr.read(line)))
}

fn prefix_sum(deltas: &[(i64, i64)], target: i64) -> i64 {
    deltas.iter().filter_map(|&(k, v)| (k <= target).then_some(v)).sum()
}

fn apply2(deltas: &mut Vec<(i64, i64)>, instr: Instr) {
    let (x, add, sub, new) = match (instr.x, instr.op, instr.ord) {
        (x, Op::Add, None) => (x, i64::MIN..i64::MAX, 0..0, vec![]),
        (x, Op::Add, Some((Ordering::Less, y))) => {
            let sum = prefix_sum(deltas, y - 1);
            (x, i64::MIN..y, 0..0, vec![(y, sum), (y + x, -sum)])
        }
        (x, Op::Add, Some((Ordering::Greater, y))) => {
            let sum = prefix_sum(deltas, y);
            (x, y + 1..i64::MAX, 0..0, vec![(y + 1, -sum), (y + 1 + x, sum)])
        }
        (x, Op::Sub, None) => (x, 0..0, i64::MIN..i64::MAX, vec![]),
        (x, Op::Sub, Some((Ordering::Less, y))) => {
            let sum = prefix_sum(deltas, y - 1);
            (x, 0..0, i64::MIN..y, vec![(y, sum), (x - y, sum)])
        }
        (x, Op::Sub, Some((Ordering::Greater, y))) => {
            let sum = prefix_sum(deltas, y);
            (x, 0..0, y + 1..i64::MAX, vec![(y + 1, -sum), (x - y, -sum)])
        }
        _ => unreachable!(),
    };
    for (k, v) in deltas.iter_mut() {
        if add.contains(k) {
            *k += x;
        } else if sub.contains(k) {
            *k = x + 1 - *k;
            *v = -*v;
        }
    }
    deltas.extend(new);
}

pub fn part2(input: &str) -> i64 {
    let mut deltas = vec![(-(1 << 62), 1), (1 << 62, -1)];
    input.lines().for_each(|line| apply2(&mut deltas, instr.read(line)));
    prefix_sum(&deltas, 2026)
}
