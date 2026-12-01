fn sort(mut ns: Vec<usize>) -> impl DoubleEndedIterator<Item = usize> {
    let mut cnts = [0; 1000];
    ns.iter().for_each(|&n| cnts[n] += 1);
    ns.sort_unstable_by_key(|&n| cnts[n]);
    ns.dedup();
    ns.into_iter()
}

pub fn part1(ns: Vec<usize>) -> usize {
    sort(ns).rev().take(3).product()
}

pub fn part2(ns: Vec<usize>) -> usize {
    sort(ns).take(3).product()
}
