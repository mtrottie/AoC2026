use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs::read_to_string,
};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "06";
const TARGET_LIGHT: usize = 2026;
const ANCHOR_COORDINATES: [(usize, i64, i64); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let graph = parse_graph(&input);
    let center = center_light(&graph);
    let target_coordinates = locate_light(&graph, TARGET_LIGHT, ANCHOR_COORDINATES);

    (
        Solution::from(center),
        Solution::Str(format!("{},{}", target_coordinates.0, target_coordinates.1)),
    )
}

fn center_light(graph: &BTreeMap<usize, BTreeSet<usize>>) -> usize {
    let mut center = None;

    for &light in graph.keys() {
        let eccentricity = distances_from(graph, light)
            .into_values()
            .max()
            .expect("A light has a distance to itself");

        if center.is_none_or(|(best_distance, best_light)| {
            eccentricity < best_distance || (eccentricity == best_distance && light < best_light)
        }) {
            center = Some((eccentricity, light));
        }
    }

    center
        .expect("The instruction manual must contain at least one light")
        .1
}

fn locate_light(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    target: usize,
    anchors: [(usize, i64, i64); 3],
) -> (i64, i64) {
    assert!(
        graph.contains_key(&target),
        "Target light {target} is missing"
    );
    for (light, _, _) in anchors {
        assert!(
            graph.contains_key(&light),
            "Anchor light {light} is missing"
        );
    }

    let side = (graph.len() as f64).sqrt() as usize;
    assert_eq!(side * side, graph.len(), "The light grid must be square");
    let corners: Vec<usize> = graph
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).then_some(light))
        .collect();
    assert_eq!(corners.len(), 4, "Expected four corner lights");

    let first_corner = corners[0];
    let first_distances = distances_from(graph, first_corner);
    let second_corner = *corners
        .iter()
        .find(|&&corner| first_distances[&corner] == side - 1)
        .expect("A corner has two adjacent corners");
    let second_distances = distances_from(graph, second_corner);

    let raw_coordinates: BTreeMap<usize, (i64, i64)> = graph
        .keys()
        .map(|&light| {
            let from_first = first_distances[&light] as i64;
            let from_second = second_distances[&light] as i64;
            let x = (from_first - from_second + side as i64 - 1) / 2;
            let y = (from_first + from_second - side as i64 + 1) / 2;
            assert!(
                from_first - from_second + side as i64 - 1 >= 0
                    && (from_first - from_second + side as i64 - 1) % 2 == 0
                    && (from_first + from_second - side as i64 + 1) >= 0
                    && (from_first + from_second - side as i64 + 1) % 2 == 0,
                "The wiring graph is not a square grid"
            );
            (light, (x, y))
        })
        .collect();

    let raw_anchor = raw_coordinates[&anchors[0].0];
    let raw_offsets: [(i64, i64); 3] = std::array::from_fn(|index| {
        let position = raw_coordinates[&anchors[index].0];
        (position.0 - raw_anchor.0, position.1 - raw_anchor.1)
    });
    let expected_offsets: [(i64, i64); 3] = std::array::from_fn(|index| {
        (
            anchors[index].1 - anchors[0].1,
            anchors[index].2 - anchors[0].2,
        )
    });

    let orientation = [
        (1, 0, 0, 1),
        (1, 0, 0, -1),
        (-1, 0, 0, 1),
        (-1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, 1, -1, 0),
        (0, -1, 1, 0),
        (0, -1, -1, 0),
    ]
    .into_iter()
    .find(|&(xx, xy, yx, yy)| {
        (1..3).all(|index| {
            let (raw_x, raw_y) = raw_offsets[index];
            (xx * raw_x + xy * raw_y, yx * raw_x + yy * raw_y) == expected_offsets[index]
        })
    })
    .expect("Anchor coordinates do not match any grid orientation");

    let target_raw = raw_coordinates[&target];
    let target_offset = (target_raw.0 - raw_anchor.0, target_raw.1 - raw_anchor.1);
    (
        anchors[0].1 + orientation.0 * target_offset.0 + orientation.1 * target_offset.1,
        anchors[0].2 + orientation.2 * target_offset.0 + orientation.3 * target_offset.1,
    )
}

fn parse_graph(input: &str) -> BTreeMap<usize, BTreeSet<usize>> {
    let mut graph = BTreeMap::new();

    for (line_index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (light, neighbors) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("Invalid connection on line {}", line_index + 1));
        let light = parse_light_id(light, line_index + 1);
        graph.entry(light).or_insert_with(BTreeSet::new);

        for neighbor in neighbors.split(',') {
            let neighbor = parse_light_id(neighbor, line_index + 1);
            graph
                .entry(light)
                .or_insert_with(BTreeSet::new)
                .insert(neighbor);
            graph
                .entry(neighbor)
                .or_insert_with(BTreeSet::new)
                .insert(light);
        }
    }

    assert!(
        !graph.is_empty(),
        "The instruction manual must not be empty"
    );
    graph
}

fn parse_light_id(value: &str, line: usize) -> usize {
    value
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("Invalid light ID on line {line}: {value}"))
}

fn distances_from(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    start: usize,
) -> BTreeMap<usize, usize> {
    let mut distances = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(light) = queue.pop_front() {
        let next_distance = distances[&light] + 1;
        for &neighbor in &graph[&light] {
            if let std::collections::btree_map::Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    assert_eq!(
        distances.len(),
        graph.len(),
        "The wiring graph must be connected"
    );
    distances
}

#[cfg(test)]
mod tests {
    use super::{center_light, locate_light, parse_graph};

    #[test]
    fn example_center_is_light_six() {
        assert_eq!(
            center_light(&parse_graph(include_str!("../../data/day06/one_test.txt"))),
            6
        );
    }

    #[test]
    fn connection_lines_are_undirected() {
        assert_eq!(center_light(&parse_graph("1-2\n2-3\n")), 2);
    }

    #[test]
    fn example_light_seven_is_at_12_22() {
        let graph = parse_graph(include_str!("../../data/day06/one_test.txt"));
        let anchors = [(1, 11, 20), (2, 10, 22), (3, 12, 20)];
        assert_eq!(locate_light(&graph, 7, anchors), (12, 22));
    }
}
