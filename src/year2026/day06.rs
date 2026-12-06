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

fn cross(u: C<i16>, v: C<i16>) -> i16 {
    u.0 * v.1 - u.1 * v.0
}

pub fn part2(input: &str) -> (i16, i16) {
    let (wires, corners) = parse(input);
    let [c1, c2, c3, c4] = corners[..] else { unreachable!() };
    let mut d1 = vec![0; 2027];
    bfs(c1, |&k| wires[k].iter().copied()).for_each(|(dist, w)| d1[w] = dist as i16);
    let c2 = match wires.len().isqrt() as i16 - 1 {
        d if d1[c2] == d => c2,
        d if d1[c3] == d => c3,
        _ => c4,
    };
    let mut d2 = vec![0; 2027];
    bfs(c2, |&k| wires[k].iter().copied()).for_each(|(dist, w)| d2[w] = dist as i16);

    let (v1, v2, v3) = (C(47, 30), C(29, 59), C(56, 35));
    let (s1, s2, s3) = (
        C(d1[1] - d1[2026], d2[1] - d2[2026]),
        C(d1[2] - d1[2026], d2[2] - d2[2026]),
        C(d1[3] - d1[2026], d2[3] - d2[2026]),
    );
    let (w1, w2, w3) = (cross(s2, s3), cross(s3, s1), cross(s1, s2));
    ((v1 * w1 + v2 * w2 + v3 * w3) / (w1 + w2 + w3)).into()
}
