use hashbrown::HashMap;

use crate::utils::parsers::*;
use std::collections::VecDeque;
use std::iter::once;

const DIRS: [i64; 4] = [-1, 1, -1000, 1000];
const L: i64 = DIRS[0];
const R: i64 = DIRS[1];

type Grid = HashMap<i64, char>;

fn parse(s: &str) -> Grid {
    s.lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(c, x)| (x != '#').then_some(((r * 1000 + c) as i64, x)))
        })
        .collect()
}

fn room(rec: &mut HashMap<char, Grid>, mun: &mut HashMap<char, Grid>, s: &str) {
    let r: Vec<_> = s.split("\n\n").collect();
    let name = delimited("Room \"", any, "\":").read(r[0]);
    rec.insert(name, parse(r[1]));
    mun.insert(name, parse(r[2]));
}

fn bfs(
    grid: &Grid,
    adj: &HashMap<char, HashMap<i64, HashMap<i64, usize>>>,
    start: (i64, i64),
) -> HashMap<(i64, i64), usize> {
    let mut dist = HashMap::new();
    let mut q = VecDeque::new();
    q.push_back((start, 0));
    while let Some((u @ (z, d), cost)) = q.pop_front() {
        if dist.get(&u).map(|&v| cost >= v).unwrap_or(false) {
            continue;
        }
        dist.insert(u, cost);
        for (&e, w) in &adj[&grid[&z]][&d] {
            q.push_back(((z, e), cost + w));
        }
        if grid.contains_key(&(z + d)) {
            q.push_back(((z + d, -d), cost + 1));
        }
    }
    dist
}

fn dists(
    grid: &Grid,
    adj: &HashMap<char, HashMap<i64, HashMap<i64, usize>>>,
    start: (i64, i64),
    d: i64,
    doors: &HashMap<i64, (i64, i64)>,
) -> (i64, HashMap<i64, usize>) {
    let dist = bfs(grid, adj, start);
    let next = doors
        .iter()
        .filter(|&(&q, _)| q != d)
        .filter_map(|(&q, v)| dist.get(v).map(|&v| (q, v)))
        .collect();
    (d, next)
}

pub fn part1(input: &str) -> usize {
    let (mut rec, mut mun) = (HashMap::new(), HashMap::new());
    input.split("\n\n\n").for_each(|s| room(&mut rec, &mut mun, s));
    let m_size = mun[&'T'].keys().map(|x| (x % 1000) + 1).max().unwrap();
    let r_size = rec[&'T'].keys().map(|x| (x % 1000) + 1).max().unwrap();

    let mut adj: HashMap<char, HashMap<i64, HashMap<i64, usize>>> = HashMap::new();
    adj.insert('.', DIRS.iter().map(|&d| (d, DIRS.iter().map(|&q| (q, 0)).collect())).collect());

    for (grids, size) in once((&mun, m_size)).chain(vec![(&rec, r_size); 9]) {
        let doors: HashMap<_, _> = DIRS.iter().map(|&d| (d, (size / 2 * (d + 1001), d))).collect();
        adj = grids
            .iter()
            .map(|(&k, grid)| {
                (k, doors.iter().map(|(&d, &start)| dists(grid, &adj, start, d, &doors)).collect())
            })
            .collect();
    }

    adj[&'T'][&L][&R]
}

pub fn part2(_input: &str) -> &str {
    " "
}
