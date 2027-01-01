use aoc_lib::char_match;
use aoc_lib::parser::{CharParser, Parser};
use aoc_lib::solution::Solution;

#[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    const COUNT: usize = Self::ALL.len();

    const fn position(self) -> usize {
        self as usize
    }

    const fn distance_to(self, next: Self) -> usize {
        let diff = (next.position() + Self::COUNT - self.position()) % Self::COUNT;
        if diff == 0 { Self::COUNT } else { diff }
    }
}

pub(crate) struct Sol;

impl Solution for Sol {
    type Parsed = Vec<Color>;

    fn parser(&self) -> impl Parser<&str, Output = Self::Parsed> {
        let parse_color = char_match! {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
        };
        parse_color.chars()
    }

    fn part1(&self, colors: &Self::Parsed) -> Option<String> {
        let mut distance: usize = 0;
        let mut curr = Color::ALL[0];
        for &next in colors {
            distance += curr.distance_to(next);
            curr = next;
        }
        Some(distance.to_string())
    }

    fn part2(&self, colors: &Self::Parsed) -> Option<String> {
        let mut color_counts = [0; Color::COUNT];
        for color in colors {
            color_counts[color.position()] += 1;
        }

        let mut distance = 0;
        let mut curr = Color::ALL[0];
        let mut order = Color::ALL;
        order[1..].reverse();

        for color in order {
            let count = color_counts[color.position()];
            if count == 0 {
                continue;
            }
            distance += curr.distance_to(color) + Color::COUNT * (count - 1);
            curr = color;
        }

        Some(distance.to_string())
    }
}

#[cfg(test)]
mod tests {
    use aoc_lib::solution::{check_part1, check_part2};

    use super::*;

    const TEST_INPUT_PART_1: &str = "obbvb";
    const TEST_INPUT_PART_2: &str = "rybryb";

    #[test]
    fn test_part1() {
        check_part1(&Sol, TEST_INPUT_PART_1, "16");
    }

    #[test]
    fn test_part2() {
        check_part2(&Sol, TEST_INPUT_PART_2, "32");
    }
}
