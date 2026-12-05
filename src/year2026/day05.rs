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
        Repl(a, b) => v.digits().map(|d| if d == a { b } else { d }).undigits(),
        Oct => v.digits_base(8).undigits(),
        Bksp => v / 10,
    };
    if out > 9999 { v } else { out }
}

fn button(i: &mut &str) -> Result<Button> {
    let b = alt((
        preceded("*", u64).map(Mul),
        preceded("/", u64).map(Div),
        separated_pair(u64, "->", u64).map(|(a, b)| Repl(a, b)),
        u64.map(Num),
        "oct".value(Oct),
        "bksp".value(Bksp),
    ));
    delimited("[", b, "]").parse_next(i)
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
