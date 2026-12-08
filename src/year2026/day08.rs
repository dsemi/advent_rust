use crate::utils::parsers::*;

fn specs<'a>(i: &mut &'a [u8]) -> Result<(&'a [u8], usize, usize)> {
    let seed = preceded("Seed: ", alpha1).parse_next(i)?;
    let start = preceded("\nPassword start: ", usize).parse_next(i)?;
    let len = preceded("\nPassword length: ", usize).parse_next(i)?;
    Ok((seed, start, len))
}

fn chr(seed: &[u8], mut i: usize) -> u8 {
    while i > seed.len() {
        let offset = i - seed.len();
        let n = (2.0 * offset as f64).sqrt().round() as usize;
        let tri = n * (n + 1) / 2;
        i = n + tri - offset;
    }
    seed[i - 1]
}

pub fn part1(input: &[u8]) -> String {
    let (seed, start, len) = specs.read(input);
    String::from_utf8((start..start + len).map(|i| chr(seed, i)).collect()).unwrap()
}

pub fn part2(input: &[u8]) -> String {
    let (seed, start, len) = specs.read(input);
    let start = start + 100000000000000;
    String::from_utf8((start..start + len).map(|i| chr(seed, i)).collect()).unwrap()
}
