fn idx(c: char) -> usize {
    "roygbv".chars().position(|x| c == x).unwrap()
}

pub fn part1(input: &str) -> usize {
    input.chars().map(idx).fold((0, idx('r')), |(acc, a), b| (acc + (5 + b - a) % 6 + 1, b)).0
}

pub fn part2(input: &str) -> usize {
    let mut colors = [false; 6];
    input.chars().for_each(|c| colors[idx(c)] = true);
    let offset = 6 - (1..6).find(|&i| colors[i]).unwrap_or(0);
    6 * input.len() - offset
}
