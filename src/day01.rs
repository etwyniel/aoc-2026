use std::{cmp::Reverse, convert::identity};

use aoc_framework::*;

pub struct Day01;

impl_day!(Day01::{part1, part2}: 2026[01], r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
");

fn solve<F: Fn(u16) -> O, O: Ord>(input: impl Iterator<Item = String>, f: F) -> u64 {
    let mut ids = [0; 1000];
    for id in input {
        let id: u16 = id.parse().unwrap();
        ids[id as usize] += 1;
    }
    ids.iter()
        .enumerate()
        .filter(|(_, count)| **count != 0)
        .sorted_by_key(|(_, count)| f(**count))
        .take(3)
        .map(|(id, _)| id)
        .product::<usize>() as u64
}

#[aoc(part = 1, example = 186276)]
fn part1(input: impl Iterator<Item = String>) -> u64 {
    solve(input, Reverse)
}

#[aoc(part = 2, example = 193050)]
fn part2(input: impl Iterator<Item = String>) -> u64 {
    solve(input, identity)
}
