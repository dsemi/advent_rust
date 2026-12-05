use crate::utils::parsers::*;
use crate::utils::*;
use Button::*;

#[derive(Clone, Copy)]
enum Button {
    Mul(u64),
    Div(u64),
    Repl(u64, u64),
    Num(u64),
    Oct,
    Bksp,
}

fn press(button: &Button, v: u64) -> u64 {
    let out = match *button {
        Num(n) => 10 * v + n,
        Mul(n) => v * n,
        Div(n) => v / n,
        Repl(a, b) => {
            let mut v = v;
            let mut out = 0;
            let mut i = 1;
            while v > 0 || i == 1 {
                let d = v % 10;
                let d = if d == a { b } else { d };
                out += i * d;
                v /= 10;
                i *= 10;
            }
            out
        }
        Oct => {
            let mut v = v;
            let mut out = 0;
            let mut i = 1;
            while v > 0 {
                out += i * (v % 8);
                v /= 8;
                i *= 10;
            }
            out
        }
        Bksp => v / 10,
    };
    if out > 9999 { v } else { out }
}

fn button(i: &mut &str) -> Result<Button> {
    delimited(
        "[",
        alt((
            preceded("*", u64).map(Mul),
            preceded("/", u64).map(Div),
            separated_pair(u64, "->", u64).map(|(a, b)| Repl(a, b)),
            u64.map(Num),
            "oct".value(Oct),
            "bksp".value(Bksp),
        )),
        "]",
    )
    .parse_next(i)
}

pub fn part1(input: &str) -> u64 {
    let buttons: Vec<_> = spaced(button).read(input);
    bfs(0, |&v| buttons.iter().map(move |b| press(b, v)))
        .take_while(|&(d, _)| d < 4)
        .map(|(_, v)| v)
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let buttons: Vec<_> = spaced(button).read(input);
    bfs(0, |&v| buttons.iter().map(move |b| press(b, v))).map(|(_, v)| v).sum()
}
