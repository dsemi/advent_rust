use crate::utils::*;
use phf::{Map, phf_map};

const U: u8 = 0b0001;
const L: u8 = 0b0010;
const R: u8 = 0b0100;
const D: u8 = 0b1000;

// [U, L, R, D]
const DIR: [C<i64>; 4] = [C(-1, 0), C(0, -1), C(0, 1), C(1, 0)];

const CONNS: Map<u8, u8> = phf_map! {
    b'#' => 0,
    b'.' => U | D | L | R,
    b'|' => U | D,
    b'-' => L | R,
    b'F' => D | R,
    b'7' => D | L,
    b'L' => U | R,
    b'J' => U | L,
};

fn adj(grid: &Grid<u8, i64>, p: C<i64>, d: usize) -> u8 {
    *grid.get(p + DIR[d]).unwrap_or(&0)
}

fn trace(grid: &mut Grid<u8, i64>, p2: bool) {
    let mut changed = true;
    while std::mem::take(&mut changed) {
        for p in grid.idxs() {
            let ds = grid[p];
            if ds.count_ones() <= 2 {
                continue;
            }
            let mut np: u8 = unbits(bits(ds).filter(|&d| (1 << (3 - d)) & adj(grid, p, d) != 0));
            let nk: u8 = unbits(bits(np).filter(|&d| adj(grid, p, d).count_ones() == 2));

            if nk.count_ones() == 2 {
                np = nk;
            } else if p2 && nk.count_ones() == 1 && np.count_ones() > 2 {
                let (mut f, mut b) = (p + DIR[nk.trailing_zeros() as usize], p);
                while grid[f].count_ones() == 2 {
                    let v = 1 << DIR.iter().position(|&v| v == b - f).unwrap();
                    (f, b) = (f + DIR[(grid[f] & !v).trailing_zeros() as usize], f);
                }
                if let Some(b) = DIR.iter().position(|&v| v == f - p) {
                    np &= !(1 << b);
                }
            }
            changed |= ds != np;
            grid[p] = np;
        }
    }
}

fn base(b: u8) -> i64 {
    match b {
        0b1001 => 2,
        0b0110 => 3,
        0b1100 => 5,
        0b1010 => 7,
        0b0101 => 11,
        0b0011 => 13,
        _ => 0,
    }
}

pub fn part1(input: &str) -> i64 {
    let grid: Grid<u8, i64> = input.bytes().collect();
    let mut grid = grid.transform(|v| CONNS[&v]);
    trace(&mut grid, false);
    grid.into_idx_iter().map(|(C(r, c), v)| base(v) * (1 + r + 1000 * c)).sum()
}

pub fn part2(input: &str) -> i64 {
    let grid: Grid<u8, i64> = input.bytes().collect();
    let mut grid = grid.transform(|v| CONNS[&v]);
    trace(&mut grid, true);
    grid.into_idx_iter().map(|(C(r, c), v)| base(v) * (1 + r + 1000 * c)).sum()
}
