use aoc_framework::*;
use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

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

impl Op {
    fn apply(self, current: u64) -> u64 {
        let next = match self {
            Op::Num(n) => current * 10 + n,
            Op::Mul(n) => current * n,
            Op::Div(n) => current / n,
            Op::Swap(n, m) => current
                .to_string()
                .bytes()
                .map(|b| (b - b'0') as u64)
                .map(|x| if x == n { m } else { x })
                .fold(0, |acc, x| acc * 10 + x),
            Op::Oct => u64::from_str(&format!("{current:o}")).unwrap(),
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

fn search(ops: &[Op], current: u64, depth: usize, found: &mut HashSet<u64>, path: &mut Vec<Op>) {
    found.insert(current);
    if depth == 3 {
        return;
    }
    for &op in ops {
        let next = op.apply(current);
        path.push(op);
        search(ops, next, depth + 1, found, path);
        path.pop();
    }
}

#[aoc(part = 1, example = 4268)]
fn part1(input: &str) -> u64 {
    let ops = input.split(' ').map(parse_op).collect_vec();
    let mut found = HashSet::new();
    search(&ops, 0, 0, &mut found, &mut Vec::new());
    found.into_iter().sum()
}

#[aoc(part = 2, example = 35332647)]
fn part2(input: &str) -> u64 {
    let ops = input.split(' ').map(parse_op).collect_vec();
    let mut found = HashSet::new();
    let mut stack = VecDeque::new();
    stack.push_back(0);
    found.insert(0);
    while let Some(current) = stack.pop_back() {
        for op in &ops {
            let next = op.apply(current);
            if found.contains(&next) {
                continue;
            }
            found.insert(next);
            stack.push_back(next);
        }
    }
    found.into_iter().sum()
}
