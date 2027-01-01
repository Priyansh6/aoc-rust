use std::time::Instant;

use crate::parser::Parser;

pub trait Solution {
    type Parsed;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed>;

    fn part1(&self, _parsed: &Self::Parsed) -> Option<String> {
        None
    }
    fn part2(&self, _parsed: &Self::Parsed) -> Option<String> {
        None
    }
}

pub fn run_solution<S: Solution>(day: u8, input: &str, sol: &S) {
    println!("============== Day {day} ==============");

    let start = Instant::now();
    let parsed = match sol.parser().parse(input) {
        Ok(parsed) => parsed,
        Err(err) => {
            println!("Parse failed: {err}");
            return;
        }
    };
    println!("Parse: {:?}", start.elapsed());

    let start = Instant::now();
    match sol.part1(&parsed) {
        Some(result) => println!("Part 1: {result} ({:?})", start.elapsed()),
        None => println!("Part 1: not implemented"),
    }

    let start = Instant::now();
    match sol.part2(&parsed) {
        Some(result) => println!("Part 2: {result} ({:?})", start.elapsed()),
        None => println!("Part 2: not implemented"),
    }
}

pub fn check_part1<S: Solution>(sol: &S, input: &str, expected: &str) {
    assert_eq!(
        sol.parser().parse(input).map(|parsed| sol.part1(&parsed)),
        Ok(Some(expected.to_string()))
    );
}

pub fn check_part2<S: Solution>(sol: &S, input: &str, expected: &str) {
    assert_eq!(
        sol.parser().parse(input).map(|parsed| sol.part2(&parsed)),
        Ok(Some(expected.to_string()))
    );
}
