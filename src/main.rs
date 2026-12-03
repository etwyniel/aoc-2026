use aoc_framework::Checker;
use std::env::args;

mod day01;
mod day02;
mod day03;
mod day04;

fn main() {
    let check_fns = [*day01::Day01, *day02::Day02, *day03::Day03, *day04::Day04];
    let token = std::env::var("AOC_TOKEN").ok();
    let filter = args().nth(1).unwrap_or_default();
    let checker = Checker::new(token, &filter).unwrap();
    for check_fn in check_fns {
        check_fn(&checker)
    }
}
