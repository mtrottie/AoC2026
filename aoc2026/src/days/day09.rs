use std::collections::VecDeque;
use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "09";
const SHAPES: [(u8, char, u64); 6] = [
    (0b0101, '|', 2),
    (0b1010, '-', 3),
    (0b0110, 'F', 5),
    (0b1100, '7', 7),
    (0b0011, 'L', 11),
    (0b1001, 'J', 13),
];
const ALL_SHAPES: u8 = (1 << SHAPES.len()) - 1;
const DIRECTIONS: [(isize, isize, u8); 4] = [
    (-1, 0, 0b0001),
    (0, 1, 0b0010),
    (1, 0, 0b0100),
    (0, -1, 0b1000),
];

type Board = Vec<Vec<u8>>;

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let board =
        parse_board(&input).unwrap_or_else(|error| panic!("Failed to parse Day 9 board: {error}"));
    let domains = deduce_shapes(&board)
        .unwrap_or_else(|error| panic!("Failed to deduce Day 9 traces: {error}"));
    let print_time = known_print_time(&domains);
    let completed = complete_single_circuit(&board)
        .unwrap_or_else(|error| panic!("Failed to complete Day 9 circuit: {error}"));
    let completed_print_time = known_print_time(&completed);

    (
        Solution::from(print_time),
        Solution::from(completed_print_time),
    )
}

fn parse_board(input: &str) -> Result<Board, String> {
    let rows: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let width = rows
        .first()
        .ok_or_else(|| "Board must not be empty".to_owned())?
        .len();
    if width == 0 {
        return Err("Board rows must not be empty".to_owned());
    }

    rows.iter()
        .enumerate()
        .map(|(row_index, row)| {
            if !row.is_ascii() || row.len() != width {
                return Err(format!(
                    "Board row {} has inconsistent width",
                    row_index + 1
                ));
            }
            row.bytes()
                .enumerate()
                .map(|(column, tile)| match tile {
                    b'#' => Ok(0),
                    b'.' => Ok(ALL_SHAPES),
                    _ => SHAPES
                        .iter()
                        .position(|&(_, glyph, _)| glyph as u8 == tile)
                        .map(|shape| 1 << shape)
                        .ok_or_else(|| {
                            format!(
                                "Invalid tile '{}' at row {}, column {}",
                                tile as char,
                                row_index + 1,
                                column + 1
                            )
                        }),
                })
                .collect()
        })
        .collect()
}

fn deduce_shapes(board: &Board) -> Result<Board, String> {
    let height = board.len();
    let width = board[0].len();
    let mut domains = board.clone();

    loop {
        let mut changed = false;
        for row in 0..height {
            for column in 0..width {
                if domains[row][column] == 0 {
                    continue;
                }

                for (dr, dc, direction) in DIRECTIONS {
                    let neighbor_row = row as isize + dr;
                    let neighbor_column = column as isize + dc;
                    if neighbor_row < 0
                        || neighbor_row >= height as isize
                        || neighbor_column < 0
                        || neighbor_column >= width as isize
                    {
                        let filtered = domains[row][column] & shapes_without(direction);
                        if filtered == 0 {
                            return Err(format!(
                                "No valid trace shape at row {}, column {}",
                                row + 1,
                                column + 1
                            ));
                        }
                        changed |= filtered != domains[row][column];
                        domains[row][column] = filtered;
                        continue;
                    }

                    let neighbor_row = neighbor_row as usize;
                    let neighbor_column = neighbor_column as usize;
                    let neighbor_domain = domains[neighbor_row][neighbor_column];
                    if neighbor_domain == 0 {
                        let filtered = domains[row][column] & shapes_without(direction);
                        if filtered == 0 {
                            return Err(format!(
                                "Trace at row {}, column {} would connect to an obstruction",
                                row + 1,
                                column + 1
                            ));
                        }
                        changed |= filtered != domains[row][column];
                        domains[row][column] = filtered;
                        continue;
                    }

                    let neighbor_direction = opposite(direction);
                    let filtered = filter_supported(
                        domains[row][column],
                        neighbor_domain,
                        direction,
                        neighbor_direction,
                    );
                    if filtered == 0 {
                        return Err(format!(
                            "No valid trace shape at row {}, column {}",
                            row + 1,
                            column + 1
                        ));
                    }
                    changed |= filtered != domains[row][column];
                    domains[row][column] = filtered;
                }
            }
        }

        if !changed {
            return Ok(domains);
        }
    }
}

fn filter_supported(domain: u8, neighbor_domain: u8, direction: u8, neighbor_direction: u8) -> u8 {
    let mut filtered = 0;
    for (shape_index, &(connections, _, _)) in SHAPES.iter().enumerate() {
        let shape_bit = 1 << shape_index;
        if domain & shape_bit == 0 {
            continue;
        }
        let connects = connections & direction != 0;
        let has_support = SHAPES
            .iter()
            .enumerate()
            .any(|(neighbor_index, &(neighbor, _, _))| {
                neighbor_domain & (1 << neighbor_index) != 0
                    && (neighbor & neighbor_direction != 0) == connects
            });
        if has_support {
            filtered |= shape_bit;
        }
    }
    filtered
}

fn shapes_without(direction: u8) -> u8 {
    SHAPES
        .iter()
        .enumerate()
        .fold(0, |domain, (index, (connections, _, _))| {
            if connections & direction == 0 {
                domain | (1 << index)
            } else {
                domain
            }
        })
}

fn opposite(direction: u8) -> u8 {
    match direction {
        0b0001 => 0b0100,
        0b0010 => 0b1000,
        0b0100 => 0b0001,
        0b1000 => 0b0010,
        _ => unreachable!("Direction must be one cardinal bit"),
    }
}

fn known_print_time(domains: &Board) -> u64 {
    let mut total = 0;
    for (row, tiles) in domains.iter().enumerate() {
        for (column, &domain) in tiles.iter().enumerate() {
            if domain.count_ones() != 1 {
                continue;
            }
            let shape_index = domain.trailing_zeros() as usize;
            let position_factor = 1 + row as u64 + 1000 * column as u64;
            total += SHAPES[shape_index].2 * position_factor;
        }
    }
    total
}

fn complete_single_circuit(board: &Board) -> Result<Board, String> {
    let mut domains = deduce_shapes(board)?;
    if search_single_circuit(board, &mut domains) {
        Ok(domains)
    } else {
        Err("No single-circuit repair satisfies the board".to_owned())
    }
}

fn search_single_circuit(board: &Board, domains: &mut Board) -> bool {
    let height = board.len();
    let width = board[0].len();
    let mut best_cell = None;
    let mut best_count = usize::MAX;
    let mut best_neighbors = 0;

    for row in 0..height {
        for column in 0..width {
            let domain = domains[row][column];
            let count = domain.count_ones() as usize;
            if count <= 1 || count > best_count {
                continue;
            }
            let constrained_neighbors = DIRECTIONS
                .iter()
                .filter_map(|&(dr, dc, _)| {
                    let neighbor_row = row as isize + dr;
                    let neighbor_column = column as isize + dc;
                    if neighbor_row < 0
                        || neighbor_row >= height as isize
                        || neighbor_column < 0
                        || neighbor_column >= width as isize
                    {
                        None
                    } else {
                        Some(domains[neighbor_row as usize][neighbor_column as usize].count_ones())
                    }
                })
                .filter(|&neighbor_count| neighbor_count == 1)
                .count();
            if count < best_count || constrained_neighbors > best_neighbors {
                best_cell = Some((row, column));
                best_count = count;
                best_neighbors = constrained_neighbors;
            }
        }
    }

    let Some((row, column)) = best_cell else {
        return is_single_circuit(board, domains);
    };
    let original = domains[row][column];
    for shape_index in 0..SHAPES.len() {
        let shape = 1 << shape_index;
        if original & shape == 0 {
            continue;
        }
        let mut candidate = domains.clone();
        candidate[row][column] = shape;
        if propagate_domains(board, &mut candidate)
            && !has_closed_subcircuit(board, &candidate)
            && search_single_circuit(board, &mut candidate)
        {
            *domains = candidate;
            return true;
        }
    }
    false
}

fn propagate_domains(board: &Board, domains: &mut Board) -> bool {
    let height = board.len();
    let width = board[0].len();
    let mut queue = VecDeque::new();
    let mut queued = vec![vec![true; width]; height];
    for row in 0..height {
        for column in 0..width {
            queue.push_back((row, column));
        }
    }

    while let Some((row, column)) = queue.pop_front() {
        queued[row][column] = false;
        if domains[row][column] == 0 {
            continue;
        }
        for (dr, dc, direction) in DIRECTIONS {
            let neighbor_row = row as isize + dr;
            let neighbor_column = column as isize + dc;
            let filtered = if neighbor_row < 0
                || neighbor_row >= height as isize
                || neighbor_column < 0
                || neighbor_column >= width as isize
            {
                domains[row][column] & shapes_without(direction)
            } else {
                let neighbor_row = neighbor_row as usize;
                let neighbor_column = neighbor_column as usize;
                let neighbor_domain = domains[neighbor_row][neighbor_column];
                if neighbor_domain == 0 {
                    domains[row][column] & shapes_without(direction)
                } else {
                    filter_supported(
                        domains[row][column],
                        neighbor_domain,
                        direction,
                        opposite(direction),
                    )
                }
            };
            if filtered == 0 {
                return false;
            }
            if filtered != domains[row][column] {
                domains[row][column] = filtered;
                if !queued[row][column] {
                    queue.push_back((row, column));
                    queued[row][column] = true;
                }
                for (neighbor_dr, neighbor_dc, _) in DIRECTIONS {
                    let neighbor_row = row as isize + neighbor_dr;
                    let neighbor_column = column as isize + neighbor_dc;
                    if neighbor_row >= 0
                        && neighbor_row < height as isize
                        && neighbor_column >= 0
                        && neighbor_column < width as isize
                    {
                        let neighbor_row = neighbor_row as usize;
                        let neighbor_column = neighbor_column as usize;
                        if !queued[neighbor_row][neighbor_column] {
                            queue.push_back((neighbor_row, neighbor_column));
                            queued[neighbor_row][neighbor_column] = true;
                        }
                    }
                }
            }
        }
    }
    true
}

fn has_closed_subcircuit(board: &Board, domains: &Board) -> bool {
    let height = board.len();
    let width = board[0].len();
    let active_count = board.iter().flatten().filter(|&&cell| cell != 0).count();
    let mut visited = vec![vec![false; width]; height];

    for start_row in 0..height {
        for start_column in 0..width {
            if domains[start_row][start_column] == 0 || visited[start_row][start_column] {
                continue;
            }
            let mut queue = VecDeque::from([(start_row, start_column)]);
            visited[start_row][start_column] = true;
            let mut size = 0;
            let mut closed = true;

            while let Some((row, column)) = queue.pop_front() {
                size += 1;
                let mut forced_degree = 0;
                for (dr, dc, direction) in DIRECTIONS {
                    if !domain_forces(domains[row][column], direction) {
                        continue;
                    }
                    forced_degree += 1;
                    let neighbor_row = row as isize + dr;
                    let neighbor_column = column as isize + dc;
                    if neighbor_row < 0
                        || neighbor_row >= height as isize
                        || neighbor_column < 0
                        || neighbor_column >= width as isize
                    {
                        return true;
                    }
                    let neighbor_row = neighbor_row as usize;
                    let neighbor_column = neighbor_column as usize;
                    let neighbor_domain = domains[neighbor_row][neighbor_column];
                    if neighbor_domain == 0 || !domain_forces(neighbor_domain, opposite(direction))
                    {
                        closed = false;
                        continue;
                    }
                    if !visited[neighbor_row][neighbor_column] {
                        visited[neighbor_row][neighbor_column] = true;
                        queue.push_back((neighbor_row, neighbor_column));
                    }
                }
                if forced_degree < 2 {
                    closed = false;
                }
            }
            if closed && size < active_count {
                return true;
            }
        }
    }
    false
}

fn domain_forces(domain: u8, direction: u8) -> bool {
    domain != 0 && domain & shapes_without(direction) == 0
}

fn is_single_circuit(board: &Board, domains: &Board) -> bool {
    if domains
        .iter()
        .flatten()
        .any(|domain| domain.count_ones() != 1 && *domain != 0)
    {
        return false;
    }
    !has_closed_subcircuit(board, domains)
}

#[cfg(test)]
mod tests {
    use super::{complete_single_circuit, deduce_shapes, known_print_time, parse_board};

    #[test]
    fn small_example_print_time() {
        let board = parse_board("F-7\n|#|\nL-J").unwrap();
        let domains = deduce_shapes(&board).unwrap();
        assert_eq!(known_print_time(&domains), 50104);
    }

    #[test]
    fn partially_deduced_example_print_time() {
        let board = parse_board("...#..\n......\nF...F.\nL..7..\n......\n...#..").unwrap();
        let domains = deduce_shapes(&board).unwrap();
        assert_eq!(known_print_time(&domains), 290521);
    }

    #[test]
    fn larger_example_print_time() {
        let board = parse_board(
            "..........\n\
             .|.F..|...\n\
             ..|....-..\n\
             ...L.F-..J\n\
             L...#...-.\n\
             .....-...|\n\
             ..7#L..|..\n\
             |.........\n\
             ..||..-.-.\n\
             ..........\n",
        )
        .unwrap();
        let domains = deduce_shapes(&board).unwrap();

        assert_eq!(known_print_time(&domains), 1_853_455);
    }

    #[test]
    fn completes_first_example_into_a_single_circuit() {
        let board = parse_board("...#..\n......\nF...F.\nL..7..\n......\n...#..").unwrap();
        let completed = complete_single_circuit(&board).unwrap();
        assert_eq!(known_print_time(&completed), 662_985);
    }

    #[test]
    fn completes_larger_example_into_a_single_circuit() {
        let board = parse_board(
            "..........\n\
             .|.F..|...\n\
             ..|....-..\n\
             ...L.F-..J\n\
             L...#...-.\n\
             .....-...|\n\
             ..7#L..|..\n\
             |.........\n\
             ..||..-.-.\n\
             ..........\n",
        )
        .unwrap();
        let completed = complete_single_circuit(&board).unwrap();

        assert_eq!(known_print_time(&completed), 2_663_193);
    }

    #[test]
    fn rejects_inconsistent_board_width() {
        assert!(parse_board("...\n..").is_err());
    }

    #[test]
    fn rejects_unknown_tiles() {
        assert!(parse_board(".X.").is_err());
    }
}
