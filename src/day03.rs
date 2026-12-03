use aoc_framework::grid::Grid;
use aoc_framework::point::Point;
use aoc_framework::*;
use rayon::prelude::{IntoParallelIterator, ParallelIterator};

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
    (0..(h - 1))
        .into_par_iter()
        .map(|y| {
            let mut count = 0;
            for x in 0..(w - 1) {
                if !g[(x, y)] {
                    continue;
                }
                for n in 1..(w - x).min(h - y) {
                    let ty = y + n;
                    let tx = x + n;
                    if g[(x, ty)] && g[(tx, y)] && g[(tx, ty)] {
                        count += 1;
                    }
                }
            }
            count
        })
        .sum()
}

#[aoc(part = 2, example = 5)]
fn part2(input: Vec<String>) -> u64 {
    let g = Grid::from_lines(input, |b| b == b'#');
    let data = g.data();
    let Point([w, h]) = g.size();
    let (w, h) = (w as usize, h as usize);
    // input is sparse, compile lists of set points per line
    // to avoid scanning empty cells repeatedly
    let mut points = vec![vec![]; h];
    for y in 0..h {
        for x in 0..w {
            if g[(x as isize, y as isize)] {
                points[y].push(x);
            }
        }
    }
    // iterate over each line in parallel
    (0..(h - 1))
        .into_par_iter()
        .map(|y| {
            let mut count = 0;
            // iterate over all set points of line y
            for &x in &points[y] {
                if x == w - 1 {
                    // on the edge, cannot form a square
                    break;
                }
                for line in y..h.min(y + x + 1) {
                    // "tilt" factor
                    let m = line - y;
                    // max x value for which a square will fit in the grid
                    // used for tilted squares
                    let max = h + x - line;
                    // find points on this line that can be used to
                    // make a square with the current point
                    for px in points[line]
                        .iter()
                        .copied()
                        .skip_while(|&px| px <= x)
                        .take_while(|&px| px < max)
                    {
                        let n = px - x;
                        let p2 = (px - m, line + n);
                        if !data[p2.0 + p2.1 * w] {
                            continue;
                        }
                        let p3 = (x - m, y + n);
                        if data[p3.0 + p3.1 * w] {
                            // both points are present
                            count += 1;
                        }
                    }
                }
            }
            count
        })
        .sum()
}
