use std::cmp;

use aoc_lib::char_match;
use aoc_lib::grid::{Grid, GridPosition};
use aoc_lib::parser::Parser;
use aoc_lib::solution::Solution;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Square {
    Blank,
    Tree,
}

pub(crate) struct Sol;

impl Solution for Sol {
    type Parsed = Grid<Square>;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed> {
        let parse_square = char_match! {
            '.' => Square::Blank,
            '#' => Square::Tree,
        };

        Grid::parser(parse_square)
    }

    fn part1(&self, forest: &Self::Parsed) -> Option<String> {
        let mut found = 0;
        for (pos, &square) in forest.iter_enumerated() {
            if square != Square::Tree {
                continue;
            }
            for side_length in 1..cmp::min(forest.width() - pos.x, forest.height() - pos.y) {
                if forest[GridPosition {
                    x: pos.x + side_length,
                    y: pos.y,
                }] != Square::Tree
                {
                    continue;
                }
                if forest[GridPosition {
                    x: pos.x,
                    y: pos.y + side_length,
                }] != Square::Tree
                {
                    continue;
                }
                if forest[GridPosition {
                    x: pos.x + side_length,
                    y: pos.y + side_length,
                }] != Square::Tree
                {
                    continue;
                }
                found += 1;
            }
        }
        Some(found.to_string())
    }

    fn part2(&self, forest: &Self::Parsed) -> Option<String> {
        let mut found = 0;
        for (pos, &square) in forest.iter_enumerated() {
            if square != Square::Tree {
                continue;
            }

            for x_offset in 1..cmp::min(forest.width() - pos.x, forest.height() - pos.y) {
                for y_offset in 0..cmp::min(pos.x + 1, forest.height() - pos.y - x_offset) {
                    if forest[GridPosition {
                        x: pos.x + x_offset,
                        y: pos.y + y_offset,
                    }] != Square::Tree
                    {
                        continue;
                    }
                    if forest[GridPosition {
                        x: pos.x - y_offset,
                        y: pos.y + x_offset,
                    }] != Square::Tree
                    {
                        continue;
                    }
                    if forest[GridPosition {
                        x: pos.x + x_offset - y_offset,
                        y: pos.y + x_offset + y_offset,
                    }] != Square::Tree
                    {
                        continue;
                    }
                    found += 1;
                }
            }
        }
        Some(found.to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_lib::solution::{check_part1, check_part2};

    use super::*;

    const TEST_INPUT: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn test_part1() {
        check_part1(&Sol, TEST_INPUT, "1");
    }

    #[test]
    fn test_part2() {
        check_part2(&Sol, TEST_INPUT, "5");
    }
}
