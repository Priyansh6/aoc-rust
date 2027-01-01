use aoc_lib::char_match;
use aoc_lib::parser::{CharParser, Parser, StrParser};
use aoc_lib::solution::Solution;
use itertools::Itertools;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn is_valid_num_instructions(barcode: &[Option<Color>], num_instructions: usize) -> bool {
    (0..num_instructions).all(|offset| {
        barcode[offset..]
            .iter()
            .step_by(num_instructions)
            .flatten()
            .all_equal()
    })
}

fn min_instructions(barcode: &[Option<Color>]) -> usize {
    (1..=barcode.len())
        .find(|&num_instructions| is_valid_num_instructions(barcode, num_instructions))
        .unwrap_or(0)
}

pub(crate) struct Sol;

impl Solution for Sol {
    type Parsed = Vec<Vec<Option<Color>>>;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed> {
        let parse_color = char_match! {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            '?' => None,
        };
        parse_color.chars().lines()
    }

    fn part1(&self, barcodes: &Self::Parsed) -> Option<String> {
        Some(
            barcodes
                .iter()
                .map(|barcode| min_instructions(barcode))
                .sum::<usize>()
                .to_string(),
        )
    }

    fn part2(&self, barcode_lines: &Self::Parsed) -> Option<String> {
        Some(min_instructions(&barcode_lines.concat()).to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_lib::solution::{check_part1, check_part2};

    use super::*;

    const TEST_INPUT_PART_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_INPUT_PART_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        check_part1(&Sol, TEST_INPUT_PART_1, "16");
    }

    #[test]
    fn test_part2() {
        check_part2(&Sol, TEST_INPUT_PART_2, "16");
    }
}
