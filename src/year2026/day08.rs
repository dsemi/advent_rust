use crate::utils::parsers::*;

fn specs<'a>(i: &mut &'a [u8]) -> Result<(&'a [u8], usize, usize)> {
    let seed = preceded("Seed: ", alpha1).parse_next(i)?;
    let start = preceded("\nPassword start: ", usize).parse_next(i)?;
    let len = preceded("\nPassword length: ", usize).parse_next(i)?;
    Ok((seed, start - 1, len))
}

fn solve(input: &[u8], add: usize) -> String {
    let (seed, start, len) = specs.read(input);
    (start + add..start + add + len)
        .map(|mut i| {
            while i >= seed.len() {
                let n = i - seed.len();
                let root = ((8 * n + 1).isqrt() - 1) / 2;
                i = 2 * root + root * (root + 1) / 2 - n;
            }
            seed[i] as char
        })
        .collect()
}

pub fn part1(input: &[u8]) -> String {
    solve(input, 0)
}

pub fn part2(input: &[u8]) -> String {
    solve(input, 100000000000000)
}
