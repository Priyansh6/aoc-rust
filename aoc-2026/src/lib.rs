#![expect(
    clippy::unwrap_used,
    // clippy::panic,
    reason = "AoC puzzle solutions panic loudly on broken input invariants"
)]

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;

use aoc_lib::solution::run_solution;
use aoc_lib::year::AOCYear;

#[derive(Debug)]
pub struct AOCYear2026;

impl AOCYear for AOCYear2026 {
    fn num_days(&self) -> u8 {
        12
    }

    fn run_day(&self, day: u8, input: &str) {
        match day {
            1 => run_solution(1, input, &day01::Sol),
            2 => run_solution(2, input, &day02::Sol),
            3 => run_solution(3, input, &day03::Sol),
            4 => run_solution(4, input, &day04::Sol),
            5 => run_solution(5, input, &day05::Sol),
            #[expect(clippy::print_stderr, reason = "reports unimplemented day to stderr")]
            _ => eprintln!("Day {day} is not implemented"),
        }
    }
}
