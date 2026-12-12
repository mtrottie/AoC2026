use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "07";

type Coordinate = (i128, i128);

#[derive(Clone)]
enum Instruction {
    At(Coordinate),
    Offset { from: String, delta: Coordinate },
    Between { first: String, second: String },
}

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let instructions = parse_instructions(&input)
        .unwrap_or_else(|error| panic!("Failed to parse Day 7 instructions: {error}"));
    let shovel = resolve_location("SHOVEL", &instructions)
        .unwrap_or_else(|error| panic!("Failed to locate SHOVEL: {error}"));
    let target = resolve_location("X", &instructions)
        .unwrap_or_else(|error| panic!("Failed to locate X: {error}"));

    (
        Solution::from(format!("{},{}", shovel.0, shovel.1).as_str()),
        Solution::from(format!("{},{}", target.0, target.1).as_str()),
    )
}

fn resolve_location(
    target: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
) -> Result<Coordinate, String> {
    let mut neighbors: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (name, definitions) in instructions {
        for definition in definitions {
            let related = match definition {
                Instruction::At(_) => continue,
                Instruction::Offset { from, .. } => vec![from.as_str()],
                Instruction::Between { first, second } => {
                    vec![first.as_str(), second.as_str()]
                }
            };
            for other in related {
                neighbors.entry(name).or_default().insert(other);
                neighbors.entry(other).or_default().insert(name);
            }
        }
    }

    let mut component = HashSet::from([target]);
    let mut queue = VecDeque::from([target]);
    while let Some(name) = queue.pop_front() {
        if let Some(related) = neighbors.get(name) {
            for &other in related {
                if component.insert(other) {
                    queue.push_back(other);
                }
            }
        }
    }

    let mut names: Vec<&str> = component.iter().copied().collect();
    names.sort_unstable();
    let indexes: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(index, &name)| (name, index))
        .collect();
    let target_index = *indexes
        .get(target)
        .ok_or_else(|| format!("No instruction found for location {target}"))?;
    let variable_count = names.len();
    let mut matrix = Vec::new();

    // Each instruction is a linear equation; solving the component handles cycles and duplicates.
    for (name, definitions) in instructions {
        let Some(&name_index) = indexes.get(name.as_str()) else {
            continue;
        };
        for definition in definitions {
            let mut row = vec![0.0; variable_count + 2];
            match definition {
                Instruction::At((x, y)) => {
                    row[name_index] = 1.0;
                    row[variable_count] = *x as f64;
                    row[variable_count + 1] = *y as f64;
                }
                Instruction::Offset { from, delta } => {
                    row[name_index] += 1.0;
                    row[indexes[from.as_str()]] -= 1.0;
                    row[variable_count] = delta.0 as f64;
                    row[variable_count + 1] = delta.1 as f64;
                }
                Instruction::Between { first, second } => {
                    row[name_index] += 2.0;
                    row[indexes[first.as_str()]] -= 1.0;
                    row[indexes[second.as_str()]] -= 1.0;
                }
            }
            matrix.push(row);
        }
    }

    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;
    for column in 0..variable_count {
        let Some(best_row) = (pivot_row..matrix.len()).max_by(|&left, &right| {
            matrix[left][column]
                .abs()
                .total_cmp(&matrix[right][column].abs())
        }) else {
            break;
        };
        if matrix[best_row][column].abs() < 1e-10 {
            continue;
        }
        matrix.swap(pivot_row, best_row);
        let divisor = matrix[pivot_row][column];
        for value in &mut matrix[pivot_row][column..] {
            *value /= divisor;
        }
        for row in 0..matrix.len() {
            if row == pivot_row {
                continue;
            }
            let factor = matrix[row][column];
            if factor.abs() < 1e-12 {
                continue;
            }
            for entry in column..variable_count + 2 {
                matrix[row][entry] -= factor * matrix[pivot_row][entry];
            }
        }
        pivot_columns.push(column);
        pivot_row += 1;
    }

    for row in &matrix[pivot_row..] {
        if row[..variable_count].iter().all(|value| value.abs() < 1e-8)
            && (row[variable_count].abs() > 1e-6 || row[variable_count + 1].abs() > 1e-6)
        {
            return Err(format!(
                "Conflicting instructions in the connected locations for {target}"
            ));
        }
    }

    let Some(target_row) = pivot_columns
        .iter()
        .position(|&column| column == target_index)
    else {
        return Err(format!(
            "Could not determine location {target} from the connected instructions"
        ));
    };
    let free_columns: HashSet<usize> = (0..variable_count)
        .filter(|column| !pivot_columns.contains(column))
        .collect();
    if free_columns
        .iter()
        .any(|&column| matrix[target_row][column].abs() > 1e-8)
    {
        return Err(format!(
            "Could not uniquely determine location {target} from the connected instructions"
        ));
    }

    Ok((
        integer_coordinate(matrix[target_row][variable_count], target)?,
        integer_coordinate(matrix[target_row][variable_count + 1], target)?,
    ))
}

fn parse_instructions(input: &str) -> Result<HashMap<String, Vec<Instruction>>, String> {
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for (line_index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (name, instruction) = if let Some((name, coordinates)) = line.split_once(" is at ") {
            (
                name,
                Instruction::At(parse_coordinate(coordinates, line_index)?),
            )
        } else if let Some((name, locations)) = line.split_once(" is between ") {
            let (first, second) = locations.split_once(" and ").ok_or_else(|| {
                format!(
                    "Invalid midpoint instruction on line {}: {line}",
                    line_index + 1
                )
            })?;
            (
                name,
                Instruction::Between {
                    first: first.to_owned(),
                    second: second.to_owned(),
                },
            )
        } else if let Some((name, offset)) = line.split_once(" is ") {
            let (delta, from) = offset.split_once(" from ").ok_or_else(|| {
                format!(
                    "Invalid offset instruction on line {}: {line}",
                    line_index + 1
                )
            })?;
            (
                name,
                Instruction::Offset {
                    from: from.to_owned(),
                    delta: parse_coordinate(delta, line_index)?,
                },
            )
        } else {
            return Err(format!(
                "Invalid instruction on line {}: {line}",
                line_index + 1
            ));
        };

        let name = name.trim();
        if name.is_empty() {
            return Err(format!("Missing location name on line {}", line_index + 1));
        }
        instructions
            .entry(name.to_owned())
            .or_default()
            .push(instruction);
    }

    Ok(instructions)
}

fn parse_coordinate(text: &str, line_index: usize) -> Result<Coordinate, String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("Invalid coordinate on line {}: {text}", line_index + 1))?;
    let x = x
        .trim()
        .parse::<i128>()
        .map_err(|error| format!("Invalid x coordinate on line {}: {error}", line_index + 1))?;
    let y = y
        .trim()
        .parse::<i128>()
        .map_err(|error| format!("Invalid y coordinate on line {}: {error}", line_index + 1))?;

    Ok((x, y))
}

fn integer_coordinate(value: f64, name: &str) -> Result<i128, String> {
    let rounded = value.round();
    if !value.is_finite()
        || (value - rounded).abs() > 1e-6
        || rounded < i64::MIN as f64
        || rounded > i64::MAX as f64
    {
        return Err(format!(
            "Location {name} does not have a representable integer coordinate"
        ));
    }
    Ok(rounded as i128)
}

#[cfg(test)]
mod tests {
    use super::{parse_instructions, resolve_location};

    fn locate(input: &str, target: &str) -> Result<(i128, i128), String> {
        let instructions = parse_instructions(input)?;
        resolve_location(target, &instructions)
    }

    #[test]
    fn example_shovel_coordinates() {
        assert_eq!(
            locate(include_str!("../../data/day07/one_test.txt"), "SHOVEL").unwrap(),
            (10185, 13797)
        );
    }

    #[test]
    fn resolves_x_coordinates() {
        let input = "X is between LEFT and RIGHT\n\
                     LEFT is at -3,7\n\
                     RIGHT is +8,-8 from LEFT\n";
        let instructions = parse_instructions(input).unwrap();

        assert_eq!(resolve_location("X", &instructions).unwrap(), (1, 3));
    }

    #[test]
    fn resolves_an_endpoint_from_its_midpoint_and_other_endpoint() {
        let input = "WGD is between X and TDWW\n\
                     WGD is at 10,10\n\
                     TDWW is at 4,6\n";
        let instructions = parse_instructions(input).unwrap();

        assert_eq!(resolve_location("X", &instructions).unwrap(), (16, 14));
    }

    #[test]
    fn resolves_x_from_the_puzzle_input() {
        let instructions = parse_instructions(include_str!("../../data/day07/one.txt")).unwrap();

        assert_eq!(
            resolve_location("X", &instructions).unwrap(),
            (12567, 15474)
        );
    }

    #[test]
    fn resolves_only_locations_needed_for_shovel() {
        let input = "SHOVEL is between LEFT and RIGHT\n\
                     LEFT is at -3,7\n\
                     RIGHT is +8,-8 from LEFT\n\
                     UNRELATED is between MISSING and UNRELATED\n";

        assert_eq!(locate(input, "SHOVEL").unwrap(), (1, 3));
    }

    #[test]
    fn ignores_duplicate_unrelated_locations() {
        let input = "SHOVEL is at 1,2\n\
                     UNUSED is at 3,4\n\
                     UNUSED is at 5,6\n";

        assert_eq!(locate(input, "SHOVEL").unwrap(), (1, 2));
    }

    #[test]
    fn reports_missing_dependency() {
        let error = locate("SHOVEL is +1,+2 from UNKNOWN", "SHOVEL").unwrap_err();

        assert!(error.contains("determine location SHOVEL"));
    }

    #[test]
    fn solves_cyclic_equations_when_they_determine_a_coordinate() {
        let input = "SHOVEL is +1,+2 from A\nA is between SHOVEL and B\nB is at 0,0";

        assert_eq!(locate(input, "SHOVEL").unwrap(), (2, 4));
    }

    #[test]
    fn rejects_non_integer_midpoint() {
        let input = "SHOVEL is between A and B\nA is at 0,0\nB is at 1,2";
        let error = locate(input, "SHOVEL").unwrap_err();

        assert!(error.contains("representable integer coordinate"));
    }
}
