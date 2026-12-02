use std::{collections::HashMap, fs::read_to_string};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "01";

pub fn solve() -> SolutionPair {
    let one = solution_one(format!(
        "{}/data/day{NUM}/one.txt",
        env!("CARGO_MANIFEST_DIR")
    ));
    let two = solution_two(format!(
        "{}/data/day{NUM}/one.txt",
        env!("CARGO_MANIFEST_DIR")
    ));

    (Solution::from(one), Solution::from(two))
}

fn solution_one(file_path: String) -> i64 {
    let mut frequencies = HashMap::new();

    for line in read_to_string(file_path).unwrap().lines() {
        let id = line.trim().parse::<i32>().unwrap();
        *frequencies.entry(id).or_insert(0) += 1;
    }

    let mut top_three: Vec<_> = frequencies.into_iter().collect();
    top_three.sort_by(|(id_a, count_a), (id_b, count_b)| {
        count_b.cmp(count_a).then_with(|| id_b.cmp(id_a))
    });

    top_three.iter().take(3).map(|(id, _)| *id as i64).product()
}

fn solution_two(file_path: String) -> i64 {
    let mut frequencies = HashMap::new();

    for line in read_to_string(file_path).unwrap().lines() {
        let id = line.trim().parse::<i32>().unwrap();
        *frequencies.entry(id).or_insert(0) += 1;
    }

    let mut bottom_three: Vec<_> = frequencies.into_iter().collect();
    bottom_three.sort_by(|(id_a, count_a), (id_b, count_b)| {
        count_a.cmp(count_b).then_with(|| id_a.cmp(id_b))
    });

    bottom_three
        .iter()
        .take(3)
        .map(|(id, _)| *id as i64)
        .product()
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_one() {
        assert_eq!(
            super::solution_one(format!(
                "{}/data/day01/one.test.txt",
                env!("CARGO_MANIFEST_DIR")
            )),
            186276
        )
    }

    #[test]
    fn example_two() {
        assert_eq!(
            super::solution_two(format!(
                "{}/data/day01/one.test.txt",
                env!("CARGO_MANIFEST_DIR")
            )),
            193050
        )
    }
}
