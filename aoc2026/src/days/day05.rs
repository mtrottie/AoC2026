use std::{
    collections::{HashSet, VecDeque},
    fs::read_to_string,
};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "05";
const MAX_PRESSES: usize = 3;
const MAX_DISPLAY: u64 = 9_999;

#[derive(Clone, Copy)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let buttons = parse_buttons(&input);

    (
        Solution::from(sum_reachable(&buttons)),
        Solution::from(sum_all_reachable(&buttons)),
    )
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|button| {
            let body = button
                .strip_prefix('[')
                .and_then(|button| button.strip_suffix(']'))
                .unwrap_or_else(|| panic!("Invalid button syntax: {button}"));

            if body == "oct" {
                Button::Octal
            } else if body == "bksp" {
                Button::Backspace
            } else if let Some(value) = body.strip_prefix('*') {
                Button::Multiply(parse_number(value, button))
            } else if let Some(value) = body.strip_prefix('/') {
                let divisor = parse_number(value, button);
                assert!(
                    divisor > 0,
                    "Division button must have a positive divisor: {button}"
                );
                Button::Divide(divisor)
            } else if let Some((from, to)) = body.split_once("->") {
                let from = parse_digit(from, button);
                let to = parse_digit(to, button);
                Button::Replace(from, to)
            } else {
                Button::Append(parse_number(body, button))
            }
        })
        .collect()
}

fn parse_number(value: &str, button: &str) -> u64 {
    value
        .parse::<u64>()
        .unwrap_or_else(|_| panic!("Invalid numeric button: {button}"))
}

fn parse_digit(value: &str, button: &str) -> u8 {
    let bytes = value.as_bytes();
    assert!(
        bytes.len() == 1 && bytes[0].is_ascii_digit(),
        "Expected a decimal digit in button: {button}"
    );
    bytes[0]
}

fn sum_reachable(buttons: &[Button]) -> u64 {
    let mut reachable = HashSet::from([0_u64]);
    let mut frontier = vec![0_u64];

    for _ in 0..MAX_PRESSES {
        let mut next_frontier = Vec::new();
        for &value in &frontier {
            for &button in buttons {
                let next_value = apply_button(value, button);
                if reachable.insert(next_value) {
                    next_frontier.push(next_value);
                }
            }
        }
        frontier = next_frontier;
    }

    reachable
        .into_iter()
        .try_fold(0_u64, u64::checked_add)
        .expect("Sum of reachable values exceeds u64")
}

fn sum_all_reachable(buttons: &[Button]) -> u64 {
    let mut reachable = [false; (MAX_DISPLAY + 1) as usize];
    let mut queue = VecDeque::from([0_u64]);
    reachable[0] = true;

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let next_value = apply_button_with_limit(value, button);
            let index = next_value as usize;
            if !reachable[index] {
                reachable[index] = true;
                queue.push_back(next_value);
            }
        }
    }

    reachable
        .iter()
        .enumerate()
        .filter(|(_, is_reachable)| **is_reachable)
        .map(|(value, _)| value as u64)
        .sum()
}

fn apply_button_with_limit(value: u64, button: Button) -> u64 {
    let result = match button {
        Button::Append(number) if value == 0 => Some(number),
        Button::Append(number) => 10_u64
            .checked_pow(number.to_string().len() as u32)
            .and_then(|scale| value.checked_mul(scale))
            .and_then(|value| value.checked_add(number)),
        Button::Multiply(factor) => value.checked_mul(factor),
        Button::Divide(divisor) => Some(value / divisor),
        Button::Replace(from, to) => decimal_digits_to_number(value.to_string().bytes().map(
            |digit| {
                if digit == from { to } else { digit }
            },
        )),
        Button::Octal => decimal_digits_to_number(format!("{value:o}").bytes()),
        Button::Backspace => Some(value / 10),
    };

    match result {
        Some(result) if result <= MAX_DISPLAY => result,
        _ => value,
    }
}

fn apply_button(value: u64, button: Button) -> u64 {
    match button {
        Button::Append(number) if value == 0 => number,
        Button::Append(number) => {
            let scale = 10_u64
                .checked_pow(number.to_string().len() as u32)
                .expect("Appended number has too many digits");
            value
                .checked_mul(scale)
                .and_then(|value| value.checked_add(number))
                .expect("Appending a number exceeds u64")
        }
        Button::Multiply(factor) => value
            .checked_mul(factor)
            .expect("Multiplication button result exceeds u64"),
        Button::Divide(divisor) => value / divisor,
        Button::Replace(from, to) => decimal_digits_to_number(value.to_string().bytes().map(
            |digit| {
                if digit == from { to } else { digit }
            },
        ))
        .expect("Replacement button result exceeds u64"),
        Button::Octal => decimal_digits_to_number(format!("{value:o}").bytes())
            .expect("Octal button result exceeds u64"),
        Button::Backspace => value / 10,
    }
}

fn decimal_digits_to_number(mut digits: impl Iterator<Item = u8>) -> Option<u64> {
    digits.try_fold(0_u64, |value, digit| {
        value
            .checked_mul(10)
            .and_then(|value| value.checked_add(u64::from(digit - b'0')))
    })
}

#[cfg(test)]
mod tests {
    use super::{
        Button, apply_button, apply_button_with_limit, parse_buttons, sum_all_reachable,
        sum_reachable,
    };

    #[test]
    fn example_sum_is_4268() {
        let buttons = parse_buttons(include_str!("../../data/day05/one_test.txt"));
        assert_eq!(sum_reachable(&buttons), 4268);
    }

    #[test]
    fn button_operations_match_their_descriptions() {
        assert_eq!(apply_button(0, Button::Append(3)), 3);
        assert_eq!(apply_button(3, Button::Append(3)), 33);
        assert_eq!(apply_button(123, Button::Append(45)), 12345);
        assert_eq!(apply_button(123, Button::Multiply(11)), 1353);
        assert_eq!(apply_button(123, Button::Multiply(0)), 0);
        assert_eq!(apply_button(118, Button::Divide(7)), 16);
        assert_eq!(apply_button(101, Button::Replace(b'1', b'8')), 808);
        assert_eq!(apply_button(123, Button::Octal), 173);
        assert_eq!(apply_button(26, Button::Backspace), 2);
        assert_eq!(apply_button(5, Button::Backspace), 0);
    }

    #[test]
    fn example_all_reachable_values_sum_to_35332647() {
        let buttons = parse_buttons(include_str!("../../data/day05/one_test.txt"));
        assert_eq!(sum_all_reachable(&buttons), 35_332_647);
    }

    #[test]
    fn results_over_four_digits_leave_the_display_unchanged() {
        assert_eq!(apply_button_with_limit(8192, Button::Multiply(2)), 8192);
        assert_eq!(apply_button_with_limit(9999, Button::Append(1)), 9999);
        assert_eq!(apply_button_with_limit(9999, Button::Octal), 9999);
        assert_eq!(apply_button_with_limit(9999, Button::Multiply(0)), 0);
    }
}
