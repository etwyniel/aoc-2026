use aoc_framework::*;
use std::collections::{HashSet, VecDeque};

pub struct Day05;

impl_day!(Day05::{part1, part2}: 2026[5], r"[9] [*9] [/2] [1->9] [oct] [bksp]");

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Op {
    Num(u64),
    Mul(u64),
    Div(u64),
    Swap(u64, u64),
    Oct,
    Bksp,
}

fn to_octal(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let rem = n % 8;
    to_octal(n / 8) * 10 + rem
}

fn swap(current: u64, n: u64, m: u64, depth: usize) -> u64 {
    if current == 0 {
        if depth == 0 && n == 0 {
            return m;
        }
        return 0;
    }
    let rem = current % 10;
    swap(current / 10, n, m, depth + 1) * 10 + if rem == n { m } else { rem }
}

impl Op {
    fn apply(self, current: u64) -> u64 {
        let next = match self {
            Op::Num(n) => current * 10 + n,
            Op::Mul(n) => current * n,
            Op::Div(n) => current / n,
            Op::Swap(n, m) => swap(current, n, m, 0),
            Op::Oct => to_octal(current),
            Op::Bksp => current / 10,
        };
        if next >= 10_000 {
            return current;
        }
        next
    }
}

fn parse_op(s: &str) -> Op {
    let mut chars = s.trim_start_matches('[').trim_end_matches(']').bytes();
    match chars.next().unwrap() {
        n @ b'0'..=b'9' => {
            let n = (n - b'0') as u64;
            if let Some(b'-') = chars.next() {
                chars.next();
                Op::Swap(n, (chars.next().unwrap() - b'0') as u64)
            } else {
                Op::Num(n)
            }
        }
        b'*' => Op::Mul((chars.next().unwrap() - b'0') as u64),
        b'/' => Op::Div((chars.next().unwrap() - b'0') as u64),
        b'o' => Op::Oct,
        b'b' => Op::Bksp,
        _ => unreachable!(),
    }
}

fn search(ops: &[Op], current: u64, depth: usize, found: &mut HashSet<u64>) {
    found.insert(current);
    if depth == 3 {
        return;
    }
    for &op in ops {
        let next = op.apply(current);
        search(ops, next, depth + 1, found);
    }
}

#[aoc(part = 1, example = 4268)]
fn part1(input: &str) -> u64 {
    let ops = input.split(' ').map(parse_op).collect_vec();
    let mut found = HashSet::new();
    search(&ops, 0, 0, &mut found);
    found.into_iter().sum()
}

#[aoc(part = 2, example = 35332647)]
fn part2(input: &str) -> u64 {
    let ops = input.split(' ').map(parse_op).collect_vec();
    let mut found = [false; 10_000];
    let mut stack = VecDeque::new();
    stack.push_back(0);
    found[0] = true;
    while let Some(current) = stack.pop_back() {
        for op in &ops {
            let next = op.apply(current);
            if found[next as usize] {
                continue;
            }
            found[next as usize] = true;
            stack.push_back(next);
        }
    }
    found
        .into_iter()
        .enumerate()
        .filter_map(|(i, f)| f.then_some(i))
        .sum::<usize>() as u64
}
