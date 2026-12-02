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
        if next_pos <= pos {
            dist += (6 - (pos - next_pos)) as u64;
        } else {
            dist += (next_pos - pos) as u64;
        }
        pos = next_pos;
    }
    dist
}

#[aoc(part = 2, example = 103)]
fn part2(input: &str) -> u64 {
    let mut counts = [0; 6];
    for b in input.trim().bytes() {
        counts[letter_to_pos(b) as usize] += 1;
    }
    let mut pos = 0;
    let mut dist = 0;
    'outer: loop {
        for i in 0..6 {
            let next_pos = (pos + 6 - i) % 6;
            let next_count = &mut counts[next_pos];
            if *next_count == 0 {
                continue;
            }
            dist += 6 - i as u64;
            *next_count -= 1;
            pos = next_pos;
            continue 'outer;
        }
        break;
    }
    dist
}
