use aoc_framework::*;

pub struct Day02;

impl_day!(Day02::{part1, part2}: 2026[2], r"roygbv", r"roygbvroygbvroygbv");

fn letter_to_pos(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[aoc(part = 1, example = 11)]
fn part1(input: &str) -> u64 {
    let mut pos = 0;
    let mut dist = 0;
    for b in input.trim().bytes() {
        let next_pos = letter_to_pos(b);
        dist += if next_pos <= pos {
            6 - (pos - next_pos)
        } else {
            next_pos - pos
        } as u64;
        pos = next_pos;
    }
    dist
}

fn letter_to_pos2(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => unreachable!(),
    }
}

#[aoc(part = 2, example = 103)]
fn part2(input: &str) -> u64 {
    // store count for each letter in array
    let mut counts = [0; 6];
    for b in input.trim().bytes() {
        counts[letter_to_pos2(b) as usize] += 1;
    }
    let mut pos = 0;
    let mut dist = 0;
    for (i, &count) in counts.iter().enumerate().filter(|&(_, &c)| c != 0) {
        dist += (6 - (i - pos) + 6 * (count - 1)) as u64;
        pos = i;
    }
    dist
}
