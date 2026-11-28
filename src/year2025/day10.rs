use crate::utils::parsers::*;
use crate::utils::*;
use rayon::prelude::*;
use streaming_iterator::StreamingIterator;

struct Machine {
    target: u32,
    buttons: Vec<u32>,
    joltage: Vec<i32>,
}

fn machine(i: &mut &str) -> Result<Machine> {
    let target = repeat(.., alt(('.'.value(0), '#'.value(1))));
    let target: Vec<_> = delimited('[', target, "] ").parse_next(i)?;
    let target = target.into_iter().rev().fold(0, |acc, n| (acc << 1) | n);
    let buttons =
        spaced(delimited('(', list(usize).map(unbits::<u32, _, _, _>), ')')).parse_next(i)?;
    let joltage = delimited('{', list(i32), '}').parse_next(i)?;
    Ok(Machine { target, buttons, joltage })
}

pub fn part1(input: &str) -> Option<usize> {
    input
        .par_lines()
        .map(|line| machine.read(line))
        .map(|m| (1..).find(|&sz| m.buttons.combinations(sz).any(|c| c.bitxor() == m.target)))
        .sum()
}

type Column = [i32; 11];

struct Subspace {
    rank: usize,
    nullity: usize,
    lcm: i32,
    rhs: Column,
    basis: Vec<Basis>,
}

struct Basis {
    limit: i32,
    cost: i32,
    vs: Column,
}

fn gaussian_elimination(m: &Machine) -> Subspace {
    let mut equations = [[0; 14]; 11];
    for row in 0..m.joltage.len() {
        equations[row][m.buttons.len()] = m.joltage[row];
    }
    for col in 0..m.buttons.len() {
        let mut limit = i32::MAX;
        for row in bits(m.buttons[col]) {
            equations[row][col] = 1;
            limit = limit.min(m.joltage[row]);
        }
        equations[m.joltage.len()][col] = limit;
    }
    let mut rank = 0;
    let mut last = m.buttons.len();
    while rank < m.joltage.len().min(last) {
        if let Some(found) = (rank..m.joltage.len())
            .filter(|&row| equations[row][rank] != 0)
            .min_by_key(|&row| equations[row][rank].abs())
        {
            equations.swap(rank, found);
            let mut pivot = equations[rank][rank];
            if pivot < 0 {
                pivot *= -1;
                equations[rank][rank..=m.buttons.len()].iter_mut().for_each(|c| *c *= -1);
            }
            for row in 0..m.joltage.len() {
                let coeff = equations[row][rank];
                if row != rank && coeff != 0 {
                    for col in 0..equations[row].len() {
                        equations[row][col] =
                            pivot * equations[row][col] - coeff * equations[rank][col];
                    }
                }
            }
            rank += 1;
        } else {
            last -= 1;
            equations[..=m.joltage.len()].iter_mut().for_each(|row| row.swap(rank, last));
        }
    }

    let lcm = (0..rank).fold(1, |lcm, pivot| num::integer::lcm(lcm, equations[pivot][pivot]));

    for (pivot, equation) in equations[..rank].iter_mut().enumerate() {
        let q = lcm / equation[pivot];
        equation[rank..=m.buttons.len()].iter_mut().for_each(|c| *c *= q);
    }

    let nullity = m.buttons.len() - rank;
    let rhs = std::array::from_fn(|row| equations[row][m.buttons.len()]);
    let basis = Vec::from_fn(nullity, |col| {
        let limit = equations[m.joltage.len()][col + rank];
        let vs = std::array::from_fn(|row| equations[row][rank + col]);
        let cost = lcm - vs[..rank].iter().sum::<i32>();
        Basis { limit, cost, vs }
    });

    Subspace { rank, nullity, lcm, rhs, basis }
}

fn recurse(s: &Subspace, mut rhs: Column, remaining: u32, presses: i32) -> Option<i32> {
    let mut temp = rhs;
    for i in bits(remaining) {
        let free = &s.basis[i];
        for (row, &v) in free.vs[..s.rank].iter().enumerate() {
            if v < 0 {
                temp[row] -= v * free.limit;
            }
        }
    }
    let mut min_value = i32::MAX;
    let mut min_index = usize::MAX;
    let mut global_lower = 0;
    let mut global_upper = 0;

    for i in bits(remaining) {
        let free = &s.basis[i];
        let mut lower = 0;
        let mut upper = free.limit;
        for (&v, &rhs) in free.vs[..s.rank].iter().zip(&temp) {
            if v > 0 {
                upper = upper.min(rhs / v);
            } else if v < 0 {
                let rhs = rhs + v * free.limit;
                lower = lower.max((rhs + v + 1) / v);
            }
        }
        let size = upper - lower + 1;
        if 0 < size && size < min_value {
            min_value = size;
            min_index = i;
            global_lower = lower;
            global_upper = upper;
        }
    }

    if min_index == usize::MAX {
        return None;
    }

    let remaining = remaining ^ (1 << min_index);
    let lower = global_lower;
    let upper = global_upper;
    let Basis { cost, vs, .. } = &s.basis[min_index];
    let cost = *cost;
    let lcm = s.lcm;

    if remaining != 0 {
        rhs[..s.rank].iter_mut().zip(vs).for_each(|(rhs, v)| *rhs -= (lower - 1) * v);

        (lower..upper + 1)
            .filter_map(|n| {
                rhs[..s.rank].iter_mut().zip(vs).for_each(|(rhs, v)| *rhs -= v);
                recurse(s, rhs, remaining, presses + n * cost)
            })
            .min()
    } else if cost >= 0 {
        (lower..upper + 1).find_map(|n| {
            let total = (presses + n * cost) / lcm;
            rhs[..s.rank].iter().zip(vs).all(|(rhs, v)| (rhs - n * v) % lcm == 0).then_some(total)
        })
    } else {
        (lower..upper + 1).rev().find_map(|n| {
            let total = (presses + n * cost) / lcm;
            rhs[..s.rank].iter().zip(vs).all(|(rhs, v)| (rhs - n * v) % lcm == 0).then_some(total)
        })
    }
}

pub fn part2(input: &str) -> i32 {
    input
        .par_lines()
        .map(|line| machine.read(line))
        .map(|m| {
            let subspace @ Subspace { rank, nullity, lcm, rhs, .. } = gaussian_elimination(&m);
            let particular_solution = rhs[..rank].iter().sum();
            if nullity == 0 {
                particular_solution / lcm
            } else {
                let remaining = (1 << subspace.basis.len()) - 1;
                recurse(&subspace, rhs, remaining, particular_solution).unwrap()
            }
        })
        .sum()
}
