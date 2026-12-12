use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "08";
const PART_TWO_OFFSET: u128 = 100_000_000_000_000;

struct Parameters {
    seed: String,
    password_start: u128,
    password_length: usize,
}

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let parameters = parse_parameters(&input)
        .unwrap_or_else(|error| panic!("Failed to parse Day 8 input: {error}"));
    let password = generate_password(
        &parameters.seed,
        parameters.password_start,
        parameters.password_length,
    )
    .unwrap_or_else(|error| panic!("Failed to generate Day 8 password: {error}"));
    let updated_start = parameters
        .password_start
        .checked_add(PART_TWO_OFFSET)
        .unwrap_or_else(|| panic!("Day 8 password start is too large"));
    let updated_password =
        generate_password(&parameters.seed, updated_start, parameters.password_length)
            .unwrap_or_else(|error| panic!("Failed to generate updated Day 8 password: {error}"));

    (
        Solution::from(password.as_str()),
        Solution::from(updated_password.as_str()),
    )
}

fn parse_parameters(input: &str) -> Result<Parameters, String> {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for (line_index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (label, value) = line
            .split_once(':')
            .ok_or_else(|| format!("Expected a label and value on line {}", line_index + 1))?;
        let label = label.trim().to_ascii_lowercase();
        let value = value.trim();

        match label.as_str() {
            "seed" => set_once(&mut seed, value.to_owned(), "seed")?,
            "password start" => {
                let start = value.parse::<u128>().map_err(|error| {
                    format!("Invalid password start on line {}: {error}", line_index + 1)
                })?;
                set_once(&mut password_start, start, "password start")?;
            }
            "password length" => {
                let length = value.parse::<usize>().map_err(|error| {
                    format!(
                        "Invalid password length on line {}: {error}",
                        line_index + 1
                    )
                })?;
                set_once(&mut password_length, length, "password length")?;
            }
            _ => {
                return Err(format!(
                    "Unknown parameter on line {}: {label}",
                    line_index + 1
                ));
            }
        }
    }

    let seed = seed.ok_or_else(|| "Missing seed".to_owned())?;
    if seed.is_empty() {
        return Err("Seed must not be empty".to_owned());
    }
    let password_start = password_start.ok_or_else(|| "Missing password start".to_owned())?;
    if password_start == 0 {
        return Err("Password start is 1-based and must be positive".to_owned());
    }
    let password_length = password_length.ok_or_else(|| "Missing password length".to_owned())?;

    Ok(Parameters {
        seed,
        password_start,
        password_length,
    })
}

fn set_once<T>(slot: &mut Option<T>, value: T, label: &str) -> Result<(), String> {
    if slot.replace(value).is_some() {
        return Err(format!("Duplicate parameter: {label}"));
    }
    Ok(())
}

fn generate_password(seed: &str, start: u128, length: usize) -> Result<String, String> {
    if start == 0 {
        return Err("Password start is 1-based and must be positive".to_owned());
    }
    if !seed.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err("Seed must contain only ASCII letters".to_owned());
    }

    let start_index = start - 1;
    let mut password = Vec::with_capacity(length);
    for offset in 0..length {
        let index = start_index
            .checked_add(offset as u128)
            .ok_or_else(|| "Password range is too large".to_owned())?;
        password.push(character_at(seed.as_bytes(), index)?);
    }

    String::from_utf8(password)
        .map_err(|error| format!("Generated password is not valid UTF-8: {error}"))
}

fn character_at(seed: &[u8], mut index: u128) -> Result<u8, String> {
    let seed_length = seed.len() as u128;
    if index < seed_length {
        return Ok(seed[index as usize]);
    }
    if seed_length < 2 {
        return Err("Seed is too short to complete extension step 2".to_owned());
    }

    while index >= seed_length {
        let mut high = 1_u128;
        while extended_length(seed_length, high)? <= index {
            high = high
                .checked_mul(2)
                .ok_or_else(|| "Requested password position is too large".to_owned())?;
        }

        let mut low = 1_u128;
        while low < high {
            let middle = low + (high - low) / 2;
            if extended_length(seed_length, middle)? > index {
                high = middle;
            } else {
                low = middle + 1;
            }
        }

        let step = low;
        let previous_length = extended_length(seed_length, step - 1)?;
        let first_source_position = step
            .checked_sub(1)
            .ok_or_else(|| "Invalid extension step".to_owned())?;
        let last_source_position = step
            .checked_mul(2)
            .and_then(|value| value.checked_sub(2))
            .ok_or_else(|| "Extension source position is too large".to_owned())?;
        if last_source_position >= previous_length {
            return Err(format!(
                "Seed is too short to complete extension step {step}"
            ));
        }
        let offset = index - previous_length;
        index = last_source_position - offset;
        if index < first_source_position {
            return Err(format!("Invalid source position in extension step {step}"));
        }
    }

    Ok(seed[index as usize])
}

fn extended_length(seed_length: u128, step: u128) -> Result<u128, String> {
    let triangular = step
        .checked_add(1)
        .and_then(|next| step.checked_mul(next))
        .and_then(|value| value.checked_div(2))
        .ok_or_else(|| "Requested password position is too large".to_owned())?;
    seed_length
        .checked_add(triangular)
        .ok_or_else(|| "Requested password position is too large".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{generate_password, parse_parameters};

    #[test]
    fn example_password() {
        assert_eq!(generate_password("abcde", 60, 8).unwrap(), "dceacbed");
    }

    #[test]
    fn updated_example_password() {
        assert_eq!(
            generate_password("abcde", 100_000_000_000_060, 8).unwrap(),
            "edebcaac"
        );
    }

    #[test]
    fn indexed_lookup_matches_explicit_extension() {
        let mut extended = b"abcde".to_vec();
        for step in 1..=100 {
            let source_start = step - 1;
            let source_end = source_start + step;
            let reversed: Vec<u8> = extended[source_start..source_end]
                .iter()
                .rev()
                .copied()
                .collect();
            extended.extend(reversed);
        }

        for start in 1..=extended.len() - 8 {
            let expected = String::from_utf8(extended[start - 1..start + 7].to_vec()).unwrap();
            assert_eq!(
                generate_password("abcde", start as u128, 8).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn parses_example_parameters() {
        let parameters =
            parse_parameters("Seed: abcde\nPassword start: 60\nPassword length: 8").unwrap();

        assert_eq!(parameters.seed, "abcde");
        assert_eq!(parameters.password_start, 60);
        assert_eq!(parameters.password_length, 8);
    }

    #[test]
    fn reads_password_already_inside_seed() {
        assert_eq!(generate_password("abcde", 2, 3).unwrap(), "bcd");
    }

    #[test]
    fn reports_a_seed_too_short_for_a_required_step() {
        let error = generate_password("a", 3, 1).unwrap_err();

        assert!(error.contains("Seed is too short"));
    }

    #[test]
    fn rejects_a_zero_based_password_start() {
        assert!(generate_password("abcde", 0, 1).is_err());
    }
}
