fn minimal(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    (1..barcode.len())
        .find(|&size| {
            (0..size).all(|i| {
                let mut colors = barcode[i..].iter().step_by(size).filter(|&&c| c != b'?');
                colors.next().is_none_or(|first| colors.all(|c| c == first))
            })
        })
        .unwrap_or(barcode.len())
}

pub fn part1(input: &str) -> usize {
    input.lines().map(minimal).sum()
}

pub fn part2(input: &str) -> usize {
    minimal(&input.replace('\n', ""))
}
