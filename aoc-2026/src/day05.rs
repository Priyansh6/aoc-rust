use std::collections::HashSet;
use std::str::FromStr;

use aoc_lib::arithmetic;
use aoc_lib::parser::{self, ParseError, Parser, StrParser};
use aoc_lib::solution::Solution;

const MAX_STEPS_PART_1: usize = 3;
const MAX_VAL_PART_2: u64 = 9999;

pub(crate) enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Octal,
    Bksp,
}

impl FromStr for Button {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "oct" {
            return Ok(Self::Octal);
        }
        if s == "bksp" {
            return Ok(Self::Bksp);
        }
        if let Some(rest) = s.strip_prefix('*') {
            return Ok(Self::Mul(parser::from_str(rest)?));
        }
        if let Some(rest) = s.strip_prefix('/') {
            return Ok(Self::Div(parser::from_str(rest)?));
        }
        if let Some((a, b)) = s.split_once("->") {
            return Ok(Self::Replace(a.to_string(), b.to_string()));
        }
        Ok(Self::Append(parser::from_str(s)?))
    }
}

impl Button {
    fn apply(&self, val: u64) -> u64 {
        match self {
            Self::Append(n) => val * 10u64.pow(arithmetic::num_digits(*n)) + n,
            Self::Mul(n) => val * n,
            Self::Div(n) => val / n,
            Self::Replace(a, b) => val.to_string().replace(a, b).parse().unwrap(),
            Self::Octal => format!("{val:o}").parse().unwrap(),
            Self::Bksp => val / 10,
        }
    }
}

fn reachable_sum(buttons: &[Button], max_steps: Option<usize>, max_val: Option<u64>) -> u64 {
    let mut reachable = HashSet::from([0u64]);
    let mut frontier = vec![0u64];

    for step in 0.. {
        if max_steps.is_some_and(|limit| step >= limit) || frontier.is_empty() {
            break;
        }
        let mut next_frontier = Vec::new();
        for val in frontier {
            for button in buttons {
                let next = button.apply(val);
                if max_val.is_some_and(|limit| next > limit) {
                    continue;
                }
                if reachable.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    reachable.into_iter().sum()
}

pub(crate) struct Sol;

impl Solution for Sol {
    type Parsed = Vec<Button>;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed> {
        parser::from_str.wrapped("[", "]").split_whitespace()
    }

    fn part1(&self, buttons: &Self::Parsed) -> Option<String> {
        Some(reachable_sum(buttons, Some(MAX_STEPS_PART_1), None).to_string())
    }

    fn part2(&self, buttons: &Self::Parsed) -> Option<String> {
        Some(reachable_sum(buttons, None, Some(MAX_VAL_PART_2)).to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_lib::solution::{check_part1, check_part2};

    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        check_part1(&Sol, TEST_INPUT, "4268");
    }

    #[test]
    fn test_part2() {
        check_part2(&Sol, TEST_INPUT, "35332647");
    }
}
