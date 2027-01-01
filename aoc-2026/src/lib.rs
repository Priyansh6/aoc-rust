// #![expect(
//     clippy::unwrap_used,
//     clippy::panic,
//     reason = "AoC puzzle solutions panic loudly on broken input invariants"
// )]

// use aoc_lib::solution::run_solution;
use aoc_lib::year::AOCYear;

#[derive(Debug)]
pub struct AOCYear2026;

impl AOCYear for AOCYear2026 {
    fn num_days(&self) -> u8 {
        12
    }

    #[expect(clippy::print_stderr, reason = "reports unimplemented day to stderr")]
    fn run_day(&self, day: u8, _input: &str) {
        eprintln!("Day {day} is not implemented");
    }
}
