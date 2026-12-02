use aoc_framework::Checker;
use std::env::args;

mod day01;
mod day02;

fn main() {
    let token = std::env::var("AOC_TOKEN").ok();
    let filter = args().nth(1).unwrap_or_default();
    Checker::new(token, &filter)
        .unwrap()
        .run::<day01::Day01>()
        .run::<day02::Day02>();
}
