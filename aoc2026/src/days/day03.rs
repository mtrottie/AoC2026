use std::{collections::HashSet, fs::read_to_string};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "03";

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));

    (
        Solution::from(count_squares(&input)),
        Solution::from(count_all_squares(&input)),
    )
}

fn count_squares(map: &str) -> usize {
    let rows = parse_map(map);
    let height = rows.len();
    let width = rows[0].len();

    let mut squares = 0;
    for top in 0..height {
        for left in 0..width {
            if !is_tree(&rows, top, left) {
                continue;
            }

            let max_side = (height - 1 - top).min(width - 1 - left);
            for side in 1..=max_side {
                if is_tree(&rows, top, left + side)
                    && is_tree(&rows, top + side, left)
                    && is_tree(&rows, top + side, left + side)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn count_all_squares(map: &str) -> usize {
    let rows = parse_map(map);
    let trees: Vec<(usize, usize)> = rows
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|(_, cell)| **cell == b'#')
                .map(move |(column, _)| (row, column))
        })
        .collect();
    let mut squares = HashSet::new();

    for first in 0..trees.len() {
        for second in first + 1..trees.len() {
            let (row_a, column_a) = trees[first];
            let (row_b, column_b) = trees[second];
            let row_delta = row_b as isize - row_a as isize;
            let column_delta = column_b as isize - column_a as isize;

            for (perpendicular_row, perpendicular_column) in
                [(-column_delta, row_delta), (column_delta, -row_delta)]
            {
                let corners = [
                    (row_a as isize, column_a as isize),
                    (row_b as isize, column_b as isize),
                    (
                        row_a as isize + perpendicular_row,
                        column_a as isize + perpendicular_column,
                    ),
                    (
                        row_b as isize + perpendicular_row,
                        column_b as isize + perpendicular_column,
                    ),
                ];

                if corners
                    .iter()
                    .all(|&(row, column)| is_tree_at(&rows, row, column))
                {
                    let mut corners = corners.map(|(row, column)| (row as usize, column as usize));
                    corners.sort_unstable();
                    squares.insert(corners);
                }
            }
        }
    }

    squares.len()
}

fn parse_map(map: &str) -> Vec<&[u8]> {
    let rows: Vec<&[u8]> = map.trim_end().lines().map(str::as_bytes).collect();
    assert!(!rows.is_empty(), "The forest map must not be empty");

    let width = rows[0].len();
    assert!(width > 0, "The forest map must not have empty rows");

    for (row_index, row) in rows.iter().enumerate() {
        assert_eq!(
            row.len(),
            width,
            "Forest map row {} has a different width",
            row_index + 1
        );
        assert!(
            row.iter().all(|cell| matches!(cell, b'#' | b'.')),
            "Forest map row {} contains an invalid cell",
            row_index + 1
        );
    }

    rows
}

fn is_tree(rows: &[&[u8]], row: usize, column: usize) -> bool {
    rows[row][column] == b'#'
}

fn is_tree_at(rows: &[&[u8]], row: isize, column: isize) -> bool {
    row >= 0
        && column >= 0
        && (row as usize) < rows.len()
        && (column as usize) < rows[0].len()
        && is_tree(rows, row as usize, column as usize)
}

#[cfg(test)]
mod tests {
    use super::{count_all_squares, count_squares};

    #[test]
    fn example_file_contains_30_squares() {
        assert_eq!(
            count_squares(include_str!("../../data/day03/one_test.txt")),
            30
        );
    }

    #[test]
    fn all_other_examples_match_their_counts() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
        ];

        for (map, expected) in examples {
            assert_eq!(count_squares(map), expected, "Failed on map:\n{map}");
        }
    }

    #[test]
    fn rotated_examples_match_their_counts() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];

        for (map, expected) in examples {
            assert_eq!(count_all_squares(map), expected, "Failed on map:\n{map}");
        }
    }

    #[test]
    fn full_grid_has_30_aligned_and_50_total_squares() {
        let map = include_str!("../../data/day03/one_test.txt");
        assert_eq!(count_squares(map), 30);
        assert_eq!(count_all_squares(map), 50);
    }
}
