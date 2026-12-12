use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "11";
const ITEM_ID: i64 = 2026;
type Interval = (i128, i128);

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Clone, Copy)]
enum Comparison {
    LessThan(i64),
    GreaterThan(i64),
}

struct Instruction {
    operation: Operation,
    condition: Option<Comparison>,
}

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let program = parse_program(&input)
        .unwrap_or_else(|error| panic!("Failed to parse Day 11 program: {error}"));
    let location = run_program(&program, ITEM_ID)
        .unwrap_or_else(|error| panic!("Failed to run Day 11 program: {error}"));
    let location_count = count_preimages(&program, ITEM_ID as i128)
        .unwrap_or_else(|error| panic!("Failed to reverse Day 11 program: {error}"));

    (
        Solution::from(location),
        Solution::from(location_count.to_string().as_str()),
    )
}

fn parse_program(input: &str) -> Result<Vec<Instruction>, String> {
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(line_index, line)| parse_instruction(line.trim(), line_index + 1))
        .collect()
}

fn parse_instruction(line: &str, line_number: usize) -> Result<Instruction, String> {
    let (expression, condition) = match line.split_once(" if ") {
        Some((expression, condition)) => {
            (expression, Some(parse_condition(condition, line_number)?))
        }
        None => (line, None),
    };

    let expression = expression
        .strip_prefix("acc = ")
        .ok_or_else(|| format!("Expected 'acc =' on line {line_number}"))?;
    let operation = if let Some(value) = expression.strip_prefix("acc + ") {
        Operation::Add(parse_integer(value, line_number)?)
    } else if let Some(value) = expression.strip_suffix(" - acc") {
        Operation::SubtractFrom(parse_integer(value, line_number)?)
    } else {
        return Err(format!(
            "Invalid accumulator operation on line {line_number}"
        ));
    };

    Ok(Instruction {
        operation,
        condition,
    })
}

fn parse_condition(text: &str, line_number: usize) -> Result<Comparison, String> {
    if let Some(value) = text.strip_prefix("acc < ") {
        Ok(Comparison::LessThan(parse_integer(value, line_number)?))
    } else if let Some(value) = text.strip_prefix("acc > ") {
        Ok(Comparison::GreaterThan(parse_integer(value, line_number)?))
    } else {
        Err(format!("Invalid condition on line {line_number}"))
    }
}

fn parse_integer(text: &str, line_number: usize) -> Result<i64, String> {
    text.parse::<i64>()
        .map_err(|error| format!("Invalid integer on line {line_number}: {error}"))
}

fn run_program(program: &[Instruction], initial_accumulator: i64) -> Result<i64, String> {
    program
        .iter()
        .enumerate()
        .try_fold(initial_accumulator, |accumulator, (index, instruction)| {
            if !instruction
                .condition
                .is_none_or(|condition| condition_matches(condition, accumulator))
            {
                return Ok(accumulator);
            }

            match instruction.operation {
                Operation::Add(value) => accumulator.checked_add(value),
                Operation::SubtractFrom(value) => value.checked_sub(accumulator),
            }
            .ok_or_else(|| format!("Accumulator overflow on instruction {}", index + 1))
        })
}

fn condition_matches(condition: Comparison, accumulator: i64) -> bool {
    match condition {
        Comparison::LessThan(value) => accumulator < value,
        Comparison::GreaterThan(value) => accumulator > value,
    }
}

fn count_preimages(program: &[Instruction], target: i128) -> Result<u128, String> {
    let mut possible = vec![(target, target)];
    for instruction in program.iter().rev() {
        possible = reverse_instruction(instruction, &possible)?;
    }

    possible.iter().try_fold(0_u128, |count, &(start, end)| {
        let length = end
            .checked_sub(start)
            .and_then(|distance| u128::try_from(distance).ok())
            .and_then(|distance| distance.checked_add(1))
            .ok_or_else(|| "Preimage count exceeds the supported range".to_owned())?;
        count
            .checked_add(length)
            .ok_or_else(|| "Preimage count exceeds the supported range".to_owned())
    })
}

fn reverse_instruction(
    instruction: &Instruction,
    output_ranges: &[Interval],
) -> Result<Vec<Interval>, String> {
    let mut input_ranges = Vec::new();
    for &(start, end) in output_ranges {
        if let Some(condition) = instruction.condition {
            input_ranges.extend(intersect_ranges(
                &[(start, end)],
                &condition_ranges(condition, false),
            ));
        }

        let (inverse_start, inverse_end) = match instruction.operation {
            Operation::Add(value) => (
                start
                    .checked_sub(value as i128)
                    .ok_or_else(|| "Preimage range overflowed".to_owned())?,
                end.checked_sub(value as i128)
                    .ok_or_else(|| "Preimage range overflowed".to_owned())?,
            ),
            Operation::SubtractFrom(value) => (
                (value as i128)
                    .checked_sub(end)
                    .ok_or_else(|| "Preimage range overflowed".to_owned())?,
                (value as i128)
                    .checked_sub(start)
                    .ok_or_else(|| "Preimage range overflowed".to_owned())?,
            ),
        };
        let transformed = [(inverse_start, inverse_end)];
        if let Some(condition) = instruction.condition {
            input_ranges.extend(intersect_ranges(
                &transformed,
                &condition_ranges(condition, true),
            ));
        } else {
            input_ranges.extend(transformed);
        }
    }
    normalize_ranges(input_ranges)
}

fn condition_ranges(condition: Comparison, matches: bool) -> Vec<Interval> {
    match (condition, matches) {
        (Comparison::LessThan(value), true) => (value as i128)
            .checked_sub(1)
            .map(|upper| vec![(i128::MIN, upper)])
            .unwrap_or_default(),
        (Comparison::LessThan(value), false) => vec![(value as i128, i128::MAX)],
        (Comparison::GreaterThan(value), true) => (value as i128)
            .checked_add(1)
            .map(|lower| vec![(lower, i128::MAX)])
            .unwrap_or_default(),
        (Comparison::GreaterThan(value), false) => vec![(i128::MIN, value as i128)],
    }
}

fn intersect_ranges(first: &[Interval], second: &[Interval]) -> Vec<Interval> {
    let mut intersections = Vec::new();
    for &(first_start, first_end) in first {
        for &(second_start, second_end) in second {
            let start = first_start.max(second_start);
            let end = first_end.min(second_end);
            if start <= end {
                intersections.push((start, end));
            }
        }
    }
    intersections
}

fn normalize_ranges(mut ranges: Vec<Interval>) -> Result<Vec<Interval>, String> {
    ranges.sort_unstable();
    let mut normalized: Vec<Interval> = Vec::new();
    for (start, end) in ranges {
        if let Some((_, previous_end)) = normalized.last_mut() {
            if start <= *previous_end
                || previous_end
                    .checked_add(1)
                    .is_some_and(|next| start <= next)
            {
                *previous_end = (*previous_end).max(end);
                continue;
            }
        }
        if start > end {
            return Err("Invalid preimage interval".to_owned());
        }
        normalized.push((start, end));
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::{count_preimages, parse_program, run_program};

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460\n\
        acc = 1538 - acc\n\
        acc = 2109 - acc if acc > 1055\n\
        acc = acc + 513\n\
        acc = acc + -8 if acc > 1554\n\
        acc = 3937 - acc\n\
        acc = 4773 - acc if acc > 2385\n\
        acc = acc + 1 if acc > 2380\n\
        acc = 4765 - acc if acc < 2382\n\
        acc = acc + -1 if acc < 2384\n\
        acc = 4769 - acc if acc < 2385\n\
        acc = acc + -359";

    #[test]
    fn example_reports_location_3545() {
        let program = parse_program(EXAMPLE).unwrap();
        assert_eq!(run_program(&program, 2026).unwrap(), 3545);
    }

    #[test]
    fn example_has_forty_locations_that_return_item_2026() {
        let program = parse_program(EXAMPLE).unwrap();
        assert_eq!(count_preimages(&program, 2026).unwrap(), 40);
    }

    #[test]
    fn inverse_handles_unconditional_translation_and_reflection() {
        let program = parse_program("acc = acc + 10\nacc = 30 - acc").unwrap();

        assert_eq!(count_preimages(&program, 15).unwrap(), 1);
        assert_eq!(count_preimages(&program, 14).unwrap(), 1);
    }

    #[test]
    fn inverse_includes_both_conditional_branches() {
        let program = parse_program("acc = acc + 10 if acc < 5").unwrap();

        assert_eq!(count_preimages(&program, 10).unwrap(), 2);
        assert_eq!(count_preimages(&program, 20).unwrap(), 1);
    }

    #[test]
    fn skips_instruction_when_condition_is_false() {
        let program = parse_program("acc = acc + 10 if acc < 5\nacc = acc + 1").unwrap();
        assert_eq!(run_program(&program, 5).unwrap(), 6);
    }

    #[test]
    fn supports_negative_values_and_greater_than_conditions() {
        let program = parse_program("acc = acc + -3\nacc = 10 - acc if acc > 0").unwrap();
        assert_eq!(run_program(&program, 4).unwrap(), 9);
    }

    #[test]
    fn reports_invalid_instructions() {
        assert!(parse_program("acc = acc * 2").is_err());
        assert!(parse_program("acc = acc + 1 if acc == 1").is_err());
    }
}
