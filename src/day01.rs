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

fn solve<F: Fn(u16) -> O, O: Ord + Copy>(input: impl Iterator<Item = String>, f: F) -> u64 {
    // ids in real input are all <1000, use array to count them
    let mut ids = [0; 1000];
    for id in input {
        let id: u16 = id.parse().unwrap();
        ids[id as usize] += 1;
    }
    // find top 3 ids according to ordering function
    let mut top3 = [None; 4];
    for (id, &count) in ids.iter().enumerate().filter(|&(_, &count)| count != 0) {
        // add current id and count at bottom of top 4
        // swap-sort with the rest of the top
        top3[0] = Some((id as u16, f(count)));
        for i in 1..4 {
            if let Some((_, next_count)) = top3[i]
                && next_count <= f(count)
            {
                break;
            }
            top3.swap(i, i - 1);
        }
    }
    top3.iter()
        .skip(1)
        .flatten()
        .map(|(id, _)| *id as u64)
        .product()
}

#[aoc(part = 1, example = 186276)]
fn part1(input: impl Iterator<Item = String>) -> u64 {
    solve(input, Reverse)
}

#[aoc(part = 2, example = 193050)]
fn part2(input: impl Iterator<Item = String>) -> u64 {
    solve(input, identity)
}
