use std::cmp::min;

const PRIMES: &[u64] = &[2, 3, 5, 7, 11, 13];

fn solve(goal: u64, prime_idx: usize) -> u64 {
    let Some(prime_idx) = prime_idx.checked_sub(1) else { return goal };

    let p = PRIMES[prime_idx];
    let mut p_power = 1;
    let mut p_sum = 1;
    let mut best = solve(goal, prime_idx);
    while p_sum < goal {
        p_power *= p;
        p_sum += p_power;

        let subgoal = goal.div_ceil(p_sum);
        best = min(best, p_power * solve(subgoal, prime_idx));
    }
    best
}

pub fn part1(n: u64) -> u64 {
    solve(n / 10, PRIMES.len())
}

pub fn part2(n: u32) -> Option<usize> {
    let mut vec = vec![0; 1000000];
    for i in 1..vec.len() {
        for e in vec.iter_mut().skip(i).step_by(i).take(50) {
            *e += 11 * i as u32;
        }
    }
    vec.into_iter().position(|x| x >= n)
}
