fn idx(c: char) -> i16 {
    "roygbv".chars().position(|x| c == x).unwrap() as i16
}

fn dist(a: i16, b: i16) -> i16 {
    (b - a - 1).rem_euclid(6) + 1
}

pub fn part1(input: &str) -> i16 {
    input.chars().map(idx).fold((0, idx('r')), |(tot, pos), next| (tot + dist(pos, next), next)).0
}

pub fn part2(input: &str) -> i16 {
    let mut colors = [0; 6];
    input.chars().for_each(|c| colors[idx(c) as usize] += 1);
    let mut tot = 0;
    let mut pos = idx('r');
    for _ in 0..input.len() {
        let next =
            (pos + 1..pos + 7).rev().map(|n| n % 6).find(|&n| colors[n as usize] > 0).unwrap();
        colors[next as usize] -= 1;
        tot += dist(pos, next);
        pos = next;
    }
    tot
}
