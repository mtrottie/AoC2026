use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "04";

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));

    (
        Solution::from(total_instructions(&input)),
        Solution::from(giant_barcode_instructions(&input)),
    )
}

fn total_instructions(input: &str) -> usize {
    input
        .lines()
        .map(|barcode| {
            assert!(!barcode.is_empty(), "Barcode lines must not be empty");
            minimum_instructions(barcode)
        })
        .sum()
}

fn giant_barcode_instructions(input: &str) -> usize {
    let barcode: String = input.lines().collect();
    minimum_instructions(&barcode)
}

fn minimum_instructions(barcode: &str) -> usize {
    let colors = barcode.as_bytes();
    assert!(!colors.is_empty(), "A barcode must not be empty");
    assert!(
        colors
            .iter()
            .all(|color| matches!(color, b'r' | b'o' | b'y' | b'g' | b'b' | b'v' | b'?')),
        "Barcode contains an invalid color"
    );

    for instruction_count in 1..=colors.len() {
        let mut instructions = vec![None; instruction_count];
        let mut matches = true;

        for (index, &color) in colors.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let instruction = &mut instructions[index % instruction_count];
            match instruction {
                Some(assigned_color) if *assigned_color != color => {
                    matches = false;
                    break;
                }
                Some(_) => {}
                None => *instruction = Some(color),
            }
        }

        if matches {
            return instruction_count;
        }
    }

    unreachable!("Printing the full barcode always produces a match")
}

#[cfg(test)]
mod tests {
    use super::{giant_barcode_instructions, minimum_instructions, total_instructions};

    #[test]
    fn example_barcodes_have_expected_minimum_instruction_counts() {
        let examples = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (barcode, expected) in examples {
            assert_eq!(minimum_instructions(barcode), expected, "{barcode}");
        }
    }

    #[test]
    fn example_file_sums_to_16_instructions() {
        assert_eq!(
            total_instructions(include_str!("../../data/day04/one_test.txt")),
            16
        );
    }

    #[test]
    fn all_unknown_barcode_needs_one_instruction() {
        assert_eq!(minimum_instructions("??????"), 1);
    }

    #[test]
    fn giant_barcode_example_needs_16_instructions() {
        let document = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(giant_barcode_instructions(document), 16);
    }
}
