use crate::utils::parsers::*;
use crate::utils::*;

fn parse(input: &str) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut adj = vec![vec![]; 2027];
    for line in input.lines() {
        let (a, bs) = separated_pair(usize, '-', list(usize)).read(line);
        for b in bs {
            adj[a].push(b);
            adj[b].push(a);
        }
    }
    let corners =
        adj.iter().enumerate().filter(|(_, adj)| adj.len() == 2).map(|(w, _)| w).collect();
    (adj, corners)
}

pub fn part1(input: &str) -> usize {
    let (wires, corners) = parse(input);
    bfs_m(corners, |&k| wires[k].iter().copied()).last().unwrap().1
}

pub fn part2(input: &str) -> (i16, i16) {
    let (wires, corners) = parse(input);
    let mut d1 = vec![0; 2027];
    let max_dist = bfs(corners[0], |&k| wires[k].iter().copied())
        .inspect(|&(dist, w)| d1[w] = dist as i16)
        .last()
        .unwrap()
        .0 as i16;
    let mut d2 = vec![0; 2027];
    let c2 = corners.into_iter().find(|&c| d1[c] == max_dist / 2).unwrap();
    bfs(c2, |&k| wires[k].iter().copied()).for_each(|(dist, w)| d2[w] = dist as i16);

    let (a, b, c, t) = (C(d1[1], d2[1]), C(d1[2], d2[2]), C(d1[3], d2[3]), C(d1[2026], d2[2026]));
    let (u, v, w) = (cross(b - t, c - t), cross(c - t, a - t), cross(a - t, b - t));
    ((C(47, 30) * u + C(29, 59) * v + C(56, 35) * w) / (u + v + w)).into()
}
