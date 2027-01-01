use std::collections::HashMap;

use aoc_lib::parser::{self, Parser, StrParser};
use aoc_lib::solution::Solution;
use itertools::Itertools;

const K_COMMON_IDS: usize = 3;

type IdType = u64;

pub(crate) struct Sol;

impl Solution for Sol {
    type Parsed = HashMap<IdType, usize>;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed> {
        parser::from_str::<IdType>
            .lines()
            .map(|ids| ids.into_iter().counts())
    }

    fn part1(&self, id_counts: &Self::Parsed) -> Option<String> {
        Some(
            id_counts
                .iter()
                .k_largest_by_key(K_COMMON_IDS, |&(_, count)| count)
                .map(|(id, _)| id)
                .product::<IdType>()
                .to_string(),
        )
    }

    fn part2(&self, id_counts: &Self::Parsed) -> Option<String> {
        Some(
            id_counts
                .iter()
                .k_smallest_by_key(K_COMMON_IDS, |&(_, count)| count)
                .map(|(id, _)| id)
                .product::<IdType>()
                .to_string(),
        )
    }
}

#[cfg(test)]
mod tests {
    use aoc_lib::solution::{check_part1, check_part2};

    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        check_part1(&Sol, TEST_INPUT, "186276");
    }

    #[test]
    fn test_part2() {
        check_part2(&Sol, TEST_INPUT, "193050");
    }
}
