use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::read_to_string;

use crate::{SolutionPair, etc::solution::Solution};

const NUM: &str = "12";
const ENTRY_ROOM: char = 'T';

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

type Rooms = std::collections::HashMap<char, Room>;
type Map = Vec<Vec<char>>;

pub fn solve() -> SolutionPair {
    let input_path = format!("{}/data/day{NUM}/one.txt", env!("CARGO_MANIFEST_DIR"));
    let input = read_to_string(&input_path)
        .unwrap_or_else(|error| panic!("Failed to read {input_path}: {error}"));
    let rooms = parse_rooms(&input)
        .unwrap_or_else(|error| panic!("Failed to parse Day 12 schematic: {error}"));
    let part_one_steps = part_one(&rooms)
        .unwrap_or_else(|error| panic!("Failed to navigate Day 12 workshop: {error}"));

    (
        Solution::from(part_one_steps),
        Solution::from("Part 2 not implemented"),
    )
}

fn unexpanded_path(rooms: &Rooms) -> Result<u64, String> {
    let map = deploy_entry_room(rooms)?;
    shortest_path(&map)
}

fn parse_rooms(input: &str) -> Result<Rooms, String> {
    let mut rooms = Rooms::new();
    let lines: Vec<&str> = input.lines().map(str::trim).collect();
    let mut index = 0;
    let mut room_size = None;
    while index < lines.len() {
        while index < lines.len() && lines[index].is_empty() {
            index += 1;
        }
        if index == lines.len() {
            break;
        }

        let name_line = lines[index];
        index += 1;
        let name = name_line
            .strip_prefix("Room \"")
            .and_then(|line| line.strip_suffix("\":"))
            .filter(|name| name.chars().count() == 1)
            .and_then(|name| name.chars().next())
            .ok_or_else(|| format!("Invalid room header: {name_line}"))?;

        while index < lines.len() && lines[index].is_empty() {
            index += 1;
        }
        let size = lines
            .get(index)
            .ok_or_else(|| format!("Room {name} is missing recursive map rows"))?
            .chars()
            .count();
        if size == 0 || room_size.is_some_and(|expected| expected != size) {
            return Err(format!("Room {name} has an inconsistent grid size"));
        }
        room_size = Some(size);
        let recursive_lines = take_grid_lines(&lines, &mut index, name, "recursive", size)?;
        let recursive = parse_grid(&recursive_lines, name, "recursive")?;
        let mundane_lines = take_grid_lines(&lines, &mut index, name, "mundane", size)?;
        let mundane = parse_grid(&mundane_lines, name, "mundane")?;
        if rooms.insert(name, Room { recursive, mundane }).is_some() {
            return Err(format!("Duplicate room definition: {name}"));
        }
    }
    if !rooms.contains_key(&ENTRY_ROOM) {
        return Err(format!("Missing entry room {ENTRY_ROOM}"));
    }
    Ok(rooms)
}

fn take_grid_lines<'a>(
    lines: &'a [&str],
    index: &mut usize,
    room: char,
    kind: &str,
    size: usize,
) -> Result<Vec<&'a str>, String> {
    while *index < lines.len() && lines[*index].is_empty() {
        *index += 1;
    }
    let end = (*index)
        .checked_add(size)
        .ok_or_else(|| format!("Room {room} {kind} map is too large"))?;
    if end > lines.len() || lines[*index..end].iter().any(|line| line.is_empty()) {
        return Err(format!("Room {room} is missing {kind} map rows"));
    }
    let rows = lines[*index..end].to_vec();
    *index = end;
    Ok(rows)
}

fn parse_grid(lines: &[&str], room: char, kind: &str) -> Result<Vec<Vec<char>>, String> {
    let mut grid = Vec::with_capacity(lines.len());
    for (row, line) in lines.iter().enumerate() {
        let cells: Vec<char> = line.chars().collect();
        if cells.len() != lines.len() {
            return Err(format!(
                "Room {room} {kind} row {} must have {} cells",
                row + 1,
                lines.len()
            ));
        }
        if kind == "mundane" && cells.iter().any(|&cell| cell != '#' && cell != '.') {
            return Err(format!(
                "Invalid tile in room {room} mundane map row {}",
                row + 1
            ));
        }
        grid.push(cells);
    }
    Ok(grid)
}

fn deploy_entry_room(rooms: &Rooms) -> Result<Map, String> {
    let names = &rooms
        .get(&ENTRY_ROOM)
        .ok_or_else(|| format!("Missing entry room {ENTRY_ROOM}"))?
        .recursive;
    let room_size = names.len();
    let mut map = Vec::with_capacity(names.len() * room_size);
    for row in names {
        let mut output_rows = vec![Vec::with_capacity(row.len() * room_size); room_size];
        for &name in row {
            let room = rooms
                .get(&name)
                .ok_or_else(|| format!("No definition for room {name}"))?;
            for (destination, source) in output_rows.iter_mut().zip(&room.mundane) {
                destination.extend_from_slice(source);
            }
        }
        map.extend(output_rows);
    }
    Ok(map)
}

const INFINITY: u64 = u64::MAX / 4;

type Interface = Vec<Vec<u64>>;

fn part_one(rooms: &Rooms) -> Result<u64, String> {
    recursive_path(rooms, 8)
}

fn recursive_path(rooms: &Rooms, expansions: u8) -> Result<u64, String> {
    if expansions == 0 {
        return unexpanded_path(rooms);
    }

    if expansions == u8::MAX {
        return Err("Too many recursive expansions".to_owned());
    }
    let mut cache: HashMap<(char, u8), Interface> = HashMap::new();
    let recursive_levels = expansions + 1;
    let interface = interface_for_room(rooms, &ENTRY_ROOM, recursive_levels, &mut cache)?;

    let n = interface.len() / 4;
    if n == 0 || interface.len() != 4 * n {
        return Err("Invalid recursive room interface".to_owned());
    }

    let mut answer = None;
    for left in 0..n {
        let source = port_index(3, left, n);
        if interface[source][source] == INFINITY {
            continue;
        }
        for right in 0..n {
            let target = port_index(1, right, n);
            if interface[target][target] == INFINITY {
                continue;
            }
            let distance = interface[source][target];
            if distance != INFINITY {
                answer = Some(answer.map_or(distance, |current: u64| current.min(distance)));
            }
        }
    }

    answer.ok_or_else(|| "No path reaches the right edge after recursive expansion".to_owned())
}

fn interface_for_room(
    rooms: &Rooms,
    room_name: &char,
    level: u8,
    cache: &mut HashMap<(char, u8), Interface>,
) -> Result<Interface, String> {
    if let Some(interface) = cache.get(&(*room_name, level)) {
        return Ok(interface.clone());
    }

    let room = rooms
        .get(room_name)
        .ok_or_else(|| format!("No definition for room {room_name}"))?;
    let n = room.mundane.len();
    if n == 0 || room.mundane.iter().any(|row| row.len() != n) {
        return Err(format!("Room {room_name} has an invalid mundane map"));
    }

    let interface = if level == 0 {
        leaf_interface(&room.mundane)?
    } else {
        if room.recursive.len() != n || room.recursive.iter().any(|row| row.len() != n) {
            return Err(format!("Room {room_name} recursive map is not square"));
        }

        let mut children = Vec::with_capacity(n * n);
        for row in &room.recursive {
            for &child_name in row {
                let child = interface_for_room(rooms, &child_name, level - 1, cache)?;
                if child.len() != 4 * n {
                    return Err(format!(
                        "Recursive room {room_name} has inconsistent child interfaces"
                    ));
                }
                children.push(child);
            }
        }
        composite_interface(n, &children)?
    };

    cache.insert((*room_name, level), interface.clone());
    Ok(interface)
}

fn port_index(side: usize, offset: usize, n: usize) -> usize {
    side * n + offset
}

fn leaf_interface(mundane: &Map) -> Result<Interface, String> {
    let n = mundane.len();
    let mut interface = vec![vec![INFINITY; 4 * n]; 4 * n];

    let mut source_ports = Vec::new();
    for column in 0..n {
        if mundane[0][column] == '.' {
            source_ports.push(port_index(0, column, n));
        }
    }
    for row in 0..n {
        if mundane[row][n - 1] == '.' {
            source_ports.push(port_index(1, row, n));
        }
    }
    for column in 0..n {
        if mundane[n - 1][column] == '.' {
            source_ports.push(port_index(2, column, n));
        }
    }
    for row in 0..n {
        if mundane[row][0] == '.' {
            source_ports.push(port_index(3, row, n));
        }
    }

    for &source in &source_ports {
        interface[source][source] = 0;
        let (start_row, start_column) = port_position(source, n);
        let mut distances = vec![vec![INFINITY as usize; n]; n];
        let mut queue = VecDeque::new();
        distances[start_row][start_column] = 0;
        queue.push_back((start_row, start_column));

        while let Some((row, column)) = queue.pop_front() {
            let distance = distances[row][column];
            for (dr, dc) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
                let next_row = row as isize + dr;
                let next_column = column as isize + dc;
                if next_row < 0
                    || next_row >= n as isize
                    || next_column < 0
                    || next_column >= n as isize
                {
                    continue;
                }
                let next_row = next_row as usize;
                let next_column = next_column as usize;
                if mundane[next_row][next_column] != '.'
                    || distances[next_row][next_column] != INFINITY as usize
                {
                    continue;
                }
                distances[next_row][next_column] = distance + 1;
                queue.push_back((next_row, next_column));
            }
        }

        for &target in &source_ports {
            let (row, column) = port_position(target, n);
            if distances[row][column] != INFINITY as usize {
                interface[source][target] = distances[row][column] as u64;
            }
        }
    }

    Ok(interface)
}

fn port_position(port: usize, n: usize) -> (usize, usize) {
    let side = port / n;
    let offset = port % n;
    match side {
        0 => (0, offset),
        1 => (offset, n - 1),
        2 => (n - 1, offset),
        _ => (offset, 0),
    }
}

fn composite_interface(n: usize, children: &[Interface]) -> Result<Interface, String> {
    if children.len() != n * n {
        return Err("Composite room has an invalid number of child rooms".to_owned());
    }

    let ports_per_child = 4 * n;
    let node_count = n * n * ports_per_child;
    let mut graph = vec![Vec::new(); node_count];

    let child_node =
        |row: usize, column: usize, port: usize| (row * n + column) * ports_per_child + port;

    for row in 0..n {
        for column in 0..n {
            let child_index = row * n + column;
            let child = &children[child_index];

            for source in 0..ports_per_child {
                if child[source][source] == INFINITY {
                    continue;
                }
                let source_node = child_node(row, column, source);
                for target in 0..ports_per_child {
                    let distance = child[source][target];
                    if distance != INFINITY {
                        let target_node = child_node(row, column, target);
                        graph[source_node].push((target_node, distance));
                    }
                }
            }

            if column + 1 < n {
                for offset in 0..n {
                    let left_port = port_index(1, offset, n);
                    let right_port = port_index(3, offset, n);
                    if child[left_port][left_port] == INFINITY
                        || children[row * n + column + 1][right_port][right_port] == INFINITY
                    {
                        continue;
                    }
                    let left_node = child_node(row, column, left_port);
                    let right_node = child_node(row, column + 1, right_port);
                    graph[left_node].push((right_node, 1));
                    graph[right_node].push((left_node, 1));
                }
            }

            if row + 1 < n {
                for offset in 0..n {
                    let top_port = port_index(0, offset, n);
                    let bottom_port = port_index(2, offset, n);
                    if child[bottom_port][bottom_port] == INFINITY
                        || children[(row + 1) * n + column][top_port][top_port] == INFINITY
                    {
                        continue;
                    }
                    let top_node = child_node(row + 1, column, top_port);
                    let bottom_node = child_node(row, column, bottom_port);
                    graph[top_node].push((bottom_node, 1));
                    graph[bottom_node].push((top_node, 1));
                }
            }
        }
    }

    let mut interface = vec![vec![INFINITY; ports_per_child]; ports_per_child];
    for offset in 0..n {
        let top = port_index(0, offset, n);
        if children[offset][top][top] != INFINITY {
            interface[top][top] = 0;
        }

        let right = port_index(1, offset, n);
        if children[offset * n + n - 1][right][right] != INFINITY {
            interface[right][right] = 0;
        }

        let bottom = port_index(2, offset, n);
        if children[(n - 1) * n + offset][bottom][bottom] != INFINITY {
            interface[bottom][bottom] = 0;
        }

        let left = port_index(3, offset, n);
        if children[offset * n][left][left] != INFINITY {
            interface[left][left] = 0;
        }
    }

    let external_ports: Vec<usize> = (0..n)
        .map(|offset| port_index(0, offset, n))
        .chain((0..n).map(|offset| port_index(1, offset, n)))
        .chain((0..n).map(|offset| port_index(2, offset, n)))
        .chain((0..n).map(|offset| port_index(3, offset, n)))
        .collect();

    for &source in &external_ports {
        if interface[source][source] == INFINITY {
            continue;
        }
        let side = source / n;
        let offset = source % n;
        let source_node = match side {
            0 => child_node(0, offset, source),
            1 => child_node(offset, n - 1, source),
            2 => child_node(n - 1, offset, source),
            _ => child_node(offset, 0, source),
        };

        let mut distances = vec![INFINITY; node_count];
        let mut queue = BinaryHeap::new();
        distances[source_node] = 0;
        queue.push(Reverse((0_u64, source_node)));

        while let Some(Reverse((distance, node))) = queue.pop() {
            if distance != distances[node] {
                continue;
            }
            for &(next, cost) in &graph[node] {
                let next_distance = distance.saturating_add(cost);
                if next_distance < distances[next] {
                    distances[next] = next_distance;
                    queue.push(Reverse((next_distance, next)));
                }
            }
        }

        for &target in &external_ports {
            if interface[target][target] == INFINITY {
                continue;
            }
            let target_side = target / n;
            let target_offset = target % n;
            let target_node = match target_side {
                0 => child_node(0, target_offset, target),
                1 => child_node(target_offset, n - 1, target),
                2 => child_node(n - 1, target_offset, target),
                3 => child_node(target_offset, 0, target),
                _ => unreachable!(),
            };
            interface[source][target] = distances[target_node];
        }
    }

    Ok(interface)
}

fn shortest_path(map: &Map) -> Result<u64, String> {
    let height = map.len();
    let width = map
        .first()
        .ok_or_else(|| "Workshop map must not be empty".to_owned())?
        .len();
    if width == 0 || map.iter().any(|row| row.len() != width) {
        return Err("Workshop map must be rectangular".to_owned());
    }

    let mut distances = vec![vec![None; width]; height];
    let mut queue = VecDeque::new();
    for (row, cells) in map.iter().enumerate() {
        if cells[0] == '.' {
            distances[row][0] = Some(0_u64);
            queue.push_back((row, 0));
        }
    }

    while let Some((row, column)) = queue.pop_front() {
        let distance = distances[row][column].expect("Queued positions have distances");
        if column == width - 1 {
            return Ok(distance);
        }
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
            if map[next_row][next_column] != '.' || distances[next_row][next_column].is_some() {
                continue;
            }
            distances[next_row][next_column] = Some(distance + 1);
            queue.push_back((next_row, next_column));
        }
    }

    Err("No path reaches the right edge".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{deploy_entry_room, parse_rooms, part_one, recursive_path, shortest_path};

    const EXAMPLE: &str = "Room \"T\":\n\
        92tt9\n\
        2929t\n\
        TTt2T\n\
        ttt29\n\
        99t9t\n\
        \n\
        ##.##\n\
        ##..#\n\
        ..#..\n\
        #...#\n\
        ##.##\n\
        \n\
        Room \"t\":\n\
        t9tt9\n\
        9t2tt\n\
        t9t9t\n\
        tt22t\n\
        9tt29\n\
        \n\
        ##.##\n\
        ##..#\n\
        ..#..\n\
        #..##\n\
        ##.##\n\
        \n\
        Room \"9\":\n\
        92229\n\
        ttt9t\n\
        t2ttt\n\
        t9t29\n\
        9tt9t\n\
        \n\
        ##.##\n\
        ###.#\n\
        ..#..\n\
        #.###\n\
        ##.##\n\
        \n\
        Room \"2\":\n\
        92299\n\
        222t2\n\
        222t2\n\
        9t222\n\
        29229\n\
        \n\
        ##.##\n\
        #..##\n\
        ..#..\n\
        ##..#\n\
        ##.##";

    #[test]
    fn unexpanded_example_fixture_takes_40_steps() {
        let rooms = parse_rooms(include_str!("../../data/day12/one_test.txt")).unwrap();
        assert_eq!(recursive_path(&rooms, 0).unwrap(), 40);
    }

    #[test]
    fn example_expands_to_25_square_map() {
        let rooms = parse_rooms(EXAMPLE).unwrap();
        let map = deploy_entry_room(&rooms).unwrap();
        assert_eq!(map.len(), 25);
        assert_eq!(map[0].len(), 25);
        assert_eq!(shortest_path(&map).unwrap(), 40);
    }

    #[test]
    fn part_one_example_takes_19_472_200_steps() {
        let rooms = parse_rooms(EXAMPLE).unwrap();
        assert_eq!(part_one(&rooms).unwrap(), 19_472_200);
    }

    #[test]
    fn reports_missing_room_definitions() {
        let input = "Room \"T\":\n\
            ABCDE\n\
            ABCDE\n\
            ABCDE\n\
            ABCDE\n\
            ABCDE\n\
            \n\
            .....\n\
            .....\n\
            .....\n\
            .....\n\
            .....";
        let rooms = parse_rooms(input).unwrap();
        assert!(deploy_entry_room(&rooms).is_err());
    }
}
