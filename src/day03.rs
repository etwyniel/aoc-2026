use aoc_framework::grid::Grid;
use aoc_framework::point::Point;
use aoc_framework::*;

pub struct Day03;

impl_day!(Day03::{part1, part2}: 2026[3], r"
.##..
.##.#
.....
#.##.
..##.
",
r"
#.###
.##.#
##.##
.#.#.
.##.#
");

#[aoc(part = 1, example = 2)]
fn part1(input: Vec<String>) -> u64 {
    let g = Grid::from_lines(input, |b| b == b'#');
    let Point([w, h]) = g.size();
    let mut count = 0;
    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            if !g[(x, y)] {
                continue;
            }
            for n in 1..((w - x).min(h - y)) {
                let ty = y + n;
                let tx = x + n;
                if g[(x, ty)] && g[(tx, y)] && g[(tx, ty)] {
                    count += 1;
                }
            }
        }
    }
    count
}

#[aoc(part = 2, example = 5)]
fn part2(input: Vec<String>) -> u64 {
    let g = Grid::from_lines(input, |b| b == b'#');
    let Point([w, h]) = g.size();
    let mut count = 0;
    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            if !g[(x, y)] {
                continue;
            }
            for n in 1..((w - x).min(h - y)) {
                for m in 0.. {
                    let p1 = [x + n, y + m];
                    let p2 = [p1[0] - m, p1[1] + n];
                    let p3 = [p2[0] - n, p2[1] - m];
                    let check =
                        || Some(*g.get(p1.into())? && *g.get(p2.into())? && *g.get(p3.into())?);
                    match check() {
                        Some(true) => {
                            count += 1;
                        }
                        None => break,
                        _ => (),
                    }
                }
            }
        }
    }
    count
}
