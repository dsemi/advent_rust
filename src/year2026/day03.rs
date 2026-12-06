use crate::utils::*;
use rayon::prelude::*;

pub fn part1(input: &str) -> usize {
    let grid: Grid<u8> = input.bytes().collect();
    grid.idxs()
        .map(|C(r, c)| {
            (1..(grid.rows - r).min(grid.cols - c))
                .filter(|d| {
                    [(r, c), (r, c + d), (r + d, c), (r + d, c + d)]
                        .iter()
                        .all(|&i| grid[i] == b'#')
                })
                .count()
        })
        .sum()
}

pub fn part2(input: &str) -> usize {
    let grid: Grid<u8, i32> = input.bytes().collect();
    let trees: Vec<_> = grid.positions(|&v| v == b'#').collect();
    trees
        .par_iter()
        .enumerate()
        .map(|(i, &tree_a)| {
            trees
                .iter()
                .skip(i + 1)
                .filter(|tree_b| tree_b.1 > tree_a.1)
                .filter(|&tree_b| {
                    let d = (tree_b - tree_a) * C(0, 1);
                    grid.get(tree_a + d).unwrap_or(&b'.') == &b'#'
                        && grid.get(tree_b + d).unwrap_or(&b'.') == &b'#'
                })
                .count()
        })
        .sum()
}
