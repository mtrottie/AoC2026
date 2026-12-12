use std::fs::read_to_string;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "10";

type Position = (usize, usize);
type Region = Vec<Vec<u8>>;
const UNREACHABLE: u64 = u64::MAX / 4;

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let product = total_minimum_instructions(&input)
        .unwrap_or_else(|error| panic!("Failed to solve Day 10 regions: {error}"));
    let broadcast_product = total_broadcast_instructions(&input)
        .unwrap_or_else(|error| panic!("Failed to solve Day 10 broadcast mode: {error}"));

    (
        Solution::from(product.to_string().as_str()),
        Solution::from(broadcast_product.to_string().as_str()),
    )
}

fn total_minimum_instructions(input: &str) -> Result<u128, String> {
    let regions = parse_regions(input)?;
    regions
        .iter()
        .enumerate()
        .try_fold(1_u128, |product, (index, region)| {
            let cost = minimum_instructions(region)
                .map_err(|error| format!("Region {}: {error}", index + 1))?;
            product
                .checked_mul(cost as u128)
                .ok_or_else(|| "Product of region instruction counts overflowed".to_owned())
        })
}

fn total_broadcast_instructions(input: &str) -> Result<u128, String> {
    let regions = parse_regions(input)?;
    regions
        .iter()
        .enumerate()
        .try_fold(1_u128, |product, (index, region)| {
            let cost = minimum_broadcast_instructions(region)
                .map_err(|error| format!("Region {}: {error}", index + 1))?;
            product
                .checked_mul(cost as u128)
                .ok_or_else(|| "Product of broadcast instruction counts overflowed".to_owned())
        })
}

fn parse_regions(input: &str) -> Result<Vec<Region>, String> {
    input
        .trim()
        .split("\n\n")
        .enumerate()
        .map(|(region_index, block)| {
            let rows: Vec<&str> = block.lines().map(str::trim).collect();
            let width = rows
                .first()
                .ok_or_else(|| format!("Region {} is empty", region_index + 1))?
                .len();
            if width == 0 {
                return Err(format!("Region {} has an empty row", region_index + 1));
            }
            rows.iter()
                .enumerate()
                .map(|(row_index, row)| {
                    if !row.is_ascii() || row.len() != width {
                        return Err(format!(
                            "Region {} row {} has inconsistent width",
                            region_index + 1,
                            row_index + 1
                        ));
                    }
                    row.bytes()
                        .enumerate()
                        .map(|(column, tile)| match tile {
                            b'#' => Ok(b'#'),
                            b'.' => Ok(b'.'),
                            b'@' => Ok(b'@'),
                            b'S' => Ok(b'S'),
                            _ => Err(format!(
                                "Invalid tile '{}' in region {}, row {}, column {}",
                                tile as char,
                                region_index + 1,
                                row_index + 1,
                                column + 1
                            )),
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}

fn minimum_instructions(region: &Region) -> Result<u64, String> {
    let height = region.len();
    let width = region[0].len();
    let robots: Vec<Position> = region
        .iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter_map(move |(column, &tile)| (tile == b'@').then_some((row, column)))
        })
        .collect();
    let shelters: Vec<Position> = region
        .iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter_map(move |(column, &tile)| (tile == b'S').then_some((row, column)))
        })
        .collect();

    if robots.len() != shelters.len() {
        return Err(format!(
            "{} robots but {} shelters",
            robots.len(),
            shelters.len()
        ));
    }

    let mut costs = Vec::with_capacity(robots.len());
    for &robot in &robots {
        let mut distances = vec![vec![None; width]; height];
        let mut queue = VecDeque::from([robot]);
        distances[robot.0][robot.1] = Some(0_u64);
        while let Some((row, column)) = queue.pop_front() {
            let distance = distances[row][column].expect("Queued positions have distances");
            for (dr, dc) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
                let next_row = row as isize + dr;
                let next_column = column as isize + dc;
                if next_row < 0
                    || next_row >= height as isize
                    || next_column < 0
                    || next_column >= width as isize
                {
                    continue;
                }
                let next_row = next_row as usize;
                let next_column = next_column as usize;
                if region[next_row][next_column] == b'#'
                    || distances[next_row][next_column].is_some()
                {
                    continue;
                }
                distances[next_row][next_column] = Some(distance + 1);
                queue.push_back((next_row, next_column));
            }
        }

        costs.push(
            shelters
                .iter()
                .map(|&(row, column)| distances[row][column])
                .map(|distance| distance.unwrap_or(UNREACHABLE))
                .collect(),
        );
    }

    let total = minimum_assignment_cost(&costs)?;
    if total >= UNREACHABLE {
        return Err("No assignment can move every robot to a separate shelter".to_owned());
    }
    Ok(total)
}

fn minimum_assignment_cost(costs: &[Vec<u64>]) -> Result<u64, String> {
    let count = costs.len();
    if count == 0 {
        return Ok(0);
    }

    let mut row_potential = vec![0_i64; count + 1];
    let mut column_potential = vec![0_i64; count + 1];
    let mut matched_row = vec![0_usize; count + 1];
    let mut previous_column = vec![0_usize; count + 1];

    for row in 1..=count {
        matched_row[0] = row;
        let mut current_column = 0;
        let mut minimum = vec![i64::MAX; count + 1];
        let mut used = vec![false; count + 1];
        loop {
            used[current_column] = true;
            let current_row = matched_row[current_column];
            let mut delta = i64::MAX;
            let mut next_column = 0;
            for column in 1..=count {
                if used[column] {
                    continue;
                }
                let reduced_cost = costs[current_row - 1][column - 1].min(i64::MAX as u64) as i64
                    - row_potential[current_row]
                    - column_potential[column];
                if reduced_cost < minimum[column] {
                    minimum[column] = reduced_cost;
                    previous_column[column] = current_column;
                }
                if minimum[column] < delta {
                    delta = minimum[column];
                    next_column = column;
                }
            }
            for column in 0..=count {
                if used[column] {
                    row_potential[matched_row[column]] += delta;
                    column_potential[column] -= delta;
                } else if column > 0 {
                    minimum[column] -= delta;
                }
            }
            current_column = next_column;
            if matched_row[current_column] == 0 {
                break;
            }
        }

        loop {
            let next_column = previous_column[current_column];
            matched_row[current_column] = matched_row[next_column];
            current_column = next_column;
            if current_column == 0 {
                break;
            }
        }
    }

    let mut total = 0_u64;
    for column in 1..=count {
        let row = matched_row[column];
        total = total
            .checked_add(costs[row - 1][column - 1])
            .ok_or_else(|| "Region instruction count overflowed".to_owned())?;
    }
    Ok(total)
}

fn minimum_broadcast_instructions(region: &Region) -> Result<u64, String> {
    let height = region.len();
    let width = region[0].len();
    let robots: Vec<usize> = region
        .iter()
        .flatten()
        .enumerate()
        .filter_map(|(position, &tile)| (tile == b'@').then_some(position))
        .collect();
    let shelters: Vec<usize> = region
        .iter()
        .flatten()
        .enumerate()
        .filter_map(|(position, &tile)| (tile == b'S').then_some(position))
        .collect();

    if robots.len() != shelters.len() {
        return Err(format!(
            "{} robots but {} shelters",
            robots.len(),
            shelters.len()
        ));
    }
    if robots.is_empty() {
        return Ok(0);
    }

    let mut is_shelter = vec![false; height * width];
    for shelter in shelters {
        is_shelter[shelter] = true;
    }
    let nearest_shelter = nearest_shelter_distances(region, &is_shelter);
    let mut start = robots;
    start.sort_unstable();
    let initial_heuristic = broadcast_heuristic(&start, &nearest_shelter);
    if initial_heuristic == UNREACHABLE {
        return Err("A robot cannot reach any shelter".to_owned());
    }

    let mut best_steps = HashMap::from([(start.clone(), 0_u64)]);
    let mut frontier = BinaryHeap::from([Reverse((initial_heuristic, 0_u64, start))]);

    while let Some(Reverse((_estimate, steps, positions))) = frontier.pop() {
        if best_steps.get(&positions) != Some(&steps) {
            continue;
        }
        if positions.iter().all(|&position| is_shelter[position]) {
            return Ok(steps);
        }

        for direction in 0..4 {
            let next = broadcast_move(region, &positions, direction);
            if next == positions {
                continue;
            }
            let next_steps = steps + 1;
            if best_steps
                .get(&next)
                .is_some_and(|&known_steps| known_steps <= next_steps)
            {
                continue;
            }
            let heuristic = broadcast_heuristic(&next, &nearest_shelter);
            if heuristic == UNREACHABLE {
                continue;
            }
            best_steps.insert(next.clone(), next_steps);
            frontier.push(Reverse((next_steps + heuristic, next_steps, next)));
        }
    }

    Err("No broadcast instruction sequence reaches all shelters".to_owned())
}

fn nearest_shelter_distances(region: &Region, is_shelter: &[bool]) -> Vec<u64> {
    let height = region.len();
    let width = region[0].len();
    let mut distances = vec![UNREACHABLE; height * width];
    let shelters: Vec<usize> = is_shelter
        .iter()
        .enumerate()
        .filter_map(|(position, &shelter)| shelter.then_some(position))
        .collect();
    let mut queue = VecDeque::new();
    for shelter in shelters {
        distances[shelter] = 0;
        queue.push_back(shelter);
    }

    while let Some(position) = queue.pop_front() {
        let row = position / width;
        let column = position % width;
        for (dr, dc) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
            let next_row = row as isize + dr;
            let next_column = column as isize + dc;
            if next_row < 0
                || next_row >= height as isize
                || next_column < 0
                || next_column >= width as isize
            {
                continue;
            }
            let next_row = next_row as usize;
            let next_column = next_column as usize;
            let next = next_row * width + next_column;
            if region[next_row][next_column] == b'#' || distances[next] != UNREACHABLE {
                continue;
            }
            distances[next] = distances[position] + 1;
            queue.push_back(next);
        }
    }
    distances
}

fn broadcast_heuristic(positions: &[usize], nearest_shelter: &[u64]) -> u64 {
    positions
        .iter()
        .map(|&position| nearest_shelter[position])
        .max()
        .unwrap_or(0)
}

fn broadcast_move(region: &Region, positions: &[usize], direction: usize) -> Vec<usize> {
    let height = region.len();
    let width = region[0].len();
    let (dr, dc) = [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)][direction];
    let mut occupied = vec![false; height * width];
    for &position in positions {
        occupied[position] = true;
    }

    let mut moving = vec![false; positions.len()];
    for (index, &position) in positions.iter().enumerate() {
        let row = position / width;
        let column = position % width;
        let next_row = row as isize + dr;
        let next_column = column as isize + dc;
        moving[index] = next_row >= 0
            && next_row < height as isize
            && next_column >= 0
            && next_column < width as isize
            && region[next_row as usize][next_column as usize] != b'#';
    }

    loop {
        let mut changed = false;
        for (index, &position) in positions.iter().enumerate() {
            if !moving[index] {
                continue;
            }
            let row = position / width;
            let column = position % width;
            let destination =
                (row as isize + dr) as usize * width + (column as isize + dc) as usize;
            if occupied[destination]
                && positions
                    .iter()
                    .enumerate()
                    .any(|(other, &other_position)| other_position == destination && !moving[other])
            {
                moving[index] = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut next: Vec<usize> = positions
        .iter()
        .enumerate()
        .map(|(index, &position)| {
            if !moving[index] {
                return position;
            }
            let row = position / width;
            let column = position % width;
            (row as isize + dr) as usize * width + (column as isize + dc) as usize
        })
        .collect();
    next.sort_unstable();
    next
}

#[cfg(test)]
mod tests {
    use super::{
        minimum_assignment_cost, minimum_broadcast_instructions, minimum_instructions,
        parse_regions, total_broadcast_instructions, total_minimum_instructions,
    };

    const EXAMPLE: &str = "###################\n\
        #@#...#@....#@....#\n\
        #.#.#.#.###.#.#####\n\
        #...#.#.#.#.#.#...#\n\
        #.#####.#.#.#.#.#.#\n\
        #....S#...#S#...#S#\n\
        ###################\n\
        \n\
        #########################\n\
        #@..#.#@....#@..#.#@....#\n\
        #.###.#.#####.#.#.#####.#\n\
        #.....#.#...#.#.#.#.#...#\n\
        #####.#.#.###.###.#.#.###\n\
        #....S#....S#....S#....S#\n\
        #########################\n\
        \n\
        #########################\n\
        #@..#...#@....#.#@......#\n\
        #.#.#.#.#.#####.#.#.#####\n\
        #.#...#.#.#.....#.#.....#\n\
        #.#######.#.###.#.#####.#\n\
        #...#...#.#...#.#.#...#.#\n\
        #.#.#.###.###.#.#.###.#.#\n\
        #.#....S#.....#S#...#..S#\n\
        #########################";

    #[test]
    fn example_region_minimum_costs() {
        let regions = parse_regions(EXAMPLE).unwrap();
        let costs: Vec<_> = regions
            .iter()
            .map(|region| minimum_instructions(region).unwrap())
            .collect();

        assert_eq!(costs, [28, 36, 48]);
    }

    #[test]
    fn example_product() {
        assert_eq!(total_minimum_instructions(EXAMPLE).unwrap(), 48_384);
    }

    #[test]
    fn example_broadcast_region_costs() {
        let regions = parse_regions(EXAMPLE).unwrap();
        let costs: Vec<_> = regions
            .iter()
            .map(|region| minimum_broadcast_instructions(region).unwrap())
            .collect();

        assert_eq!(costs, [21, 16, 34]);
    }

    #[test]
    fn example_broadcast_product() {
        assert_eq!(total_broadcast_instructions(EXAMPLE).unwrap(), 21 * 16 * 34);
    }

    #[test]
    fn assignment_finds_global_minimum() {
        assert_eq!(
            minimum_assignment_cost(&[vec![1, 2], vec![2, 100]]).unwrap(),
            4
        );
    }
}
