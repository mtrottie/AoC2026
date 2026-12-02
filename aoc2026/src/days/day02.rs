use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "02";

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let program = input.trim();

    (
        Solution::from(total_distance(program)),
        Solution::from(maximum_distance(program)),
    )
}

fn total_distance(program: &str) -> u64 {
    let mut current_waypoint = 0_u64;
    let mut total_distance = 0_u64;

    for instruction in program.chars() {
        let next_waypoint = match instruction {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid waypoint color: {instruction}"),
        };

        let distance = (next_waypoint + 6 - current_waypoint) % 6;
        total_distance += if distance == 0 { 6 } else { distance };
        current_waypoint = next_waypoint;
    }

    total_distance
}

fn maximum_distance(program: &str) -> u64 {
    let mut remaining = [0_u64; 6];
    for instruction in program.chars() {
        let color = match instruction {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid waypoint color: {instruction}"),
        };
        remaining[color] += 1;
    }

    let mut current_waypoint = 0_u64;
    let mut total_distance = 0_u64;

    while remaining.iter().any(|&count| count > 0) {
        let next_waypoint = (0..6)
            .filter(|&color| remaining[color] > 0)
            .max_by_key(|&color| {
                let distance = (color as u64 + 6 - current_waypoint) % 6;
                if distance == 0 { 6 } else { distance }
            })
            .expect("At least one instruction remains");

        let distance = (next_waypoint as u64 + 6 - current_waypoint) % 6;
        total_distance += if distance == 0 { 6 } else { distance };
        remaining[next_waypoint] -= 1;
        current_waypoint = next_waypoint as u64;
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::{maximum_distance, total_distance};

    #[test]
    fn example_obbvb() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn example_roygbv() {
        assert_eq!(total_distance("roygbv"), 11);
    }

    #[test]
    fn example_vbgyor() {
        assert_eq!(total_distance("vbgyor"), 30);
    }

    #[test]
    fn example_vvvvvv() {
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn rearranged_example_rybryb() {
        assert_eq!(maximum_distance("rybryb"), 32);
    }

    #[test]
    fn rearranged_example_vrvbvg() {
        assert_eq!(maximum_distance("vrvbvg"), 33);
    }

    #[test]
    fn rearranged_example_groovyyoyo() {
        assert_eq!(maximum_distance("groovyyoyo"), 55);
    }

    #[test]
    fn rearranged_example_repeating_colors() {
        assert_eq!(maximum_distance("roygbvroygbvroygbv"), 103);
    }
}
