use crate::utils::*;
use hashbrown::HashMap;
use priority_queue::PriorityQueue;
use rayon::prelude::*;
use std::cmp::Reverse;

fn adj(grid: &Grid<char, i32>, p: C<i32>) -> Vec<C<i32>> {
    vec![p + C(1, 0), p + C(0, 1), p + C(-1, 0), p + C(0, -1)]
        .into_iter()
        .filter(|&x| *grid.get(x).unwrap_or(&'#') != '#')
        .collect()
}

fn solve(grid: &Grid<char, i32>) -> usize {
    grid.positions(|&v| v == '@')
        .map(|bot| {
            bfs(bot, |&p| adj(grid, p)).find_map(|(d, p)| (grid[p] == 'S').then_some(d)).unwrap()
        })
        .sum()
}

pub fn part1(input: &str) -> usize {
    let regions: Vec<Grid<char, i32>> = input.split("\n\n").map(|s| s.chars().collect()).collect();
    regions.par_iter().map(solve).product()
}

fn adj2(grid: &Grid<char, i32>, ps: &[C<i32>]) -> Vec<Vec<C<i32>>> {
    fn mv(grid: &Grid<char, i32>, p: C<i32>, d: C<i32>) -> C<i32> {
        if *grid.get(p + d).unwrap_or(&'#') != '#' { p + d } else { p }
    }

    vec![C(1, 0), C(0, 1), C(-1, 0), C(0, -1)]
        .into_iter()
        .map(|d| ps.iter().map(|&p| mv(grid, p, d)).collect())
        .collect()
}

fn heur(dists: &HashMap<C<i32>, usize>, bots: &[C<i32>]) -> usize {
    bots.iter().map(|bot| dists[bot]).max().unwrap()
}

fn solve2(grid: &Grid<char, i32>) -> usize {
    let bots: Vec<_> = grid.positions(|&v| v == '@').collect();
    let safes: Vec<_> = grid.positions(|&v| v == 'S').collect();
    let mut dists = HashMap::new();
    safes.iter().for_each(|&safe| {
        bfs(safe, |&p| adj(grid, p)).for_each(|(dist, pos)| {
            dists.insert(pos, dist);
        })
    });
    let mut open_set = PriorityQueue::new();
    let mut g_score = HashMap::new();
    g_score.insert(bots.clone(), 0);
    let f = heur(&dists, &bots);
    open_set.push(bots, Reverse(f));

    while let Some((bots, Reverse(f))) = open_set.pop() {
        if bots == safes {
            return f;
        }
        for neighb in adj2(grid, &bots) {
            let tent_g = g_score[&bots] + 1;
            if tent_g < *g_score.get(&neighb).unwrap_or(&usize::MAX) {
                g_score.insert(neighb.clone(), tent_g);
                let f = tent_g + heur(&dists, &neighb);
                open_set.push_increase(neighb, Reverse(f));
            }
        }
    }
    unreachable!()
}

pub fn part2(input: &str) -> usize {
    let regions: Vec<Grid<char, i32>> = input.split("\n\n").map(|s| s.chars().collect()).collect();
    regions.par_iter().map(solve2).product()
}
