use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "12"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"; // TODO: Add the test input

#[derive(Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    direction: Direction,
    position: (usize, usize),
}

impl State {
    fn from(cost: usize, direction: Direction, position: (usize, usize)) -> Self {
        State {
            cost,
            direction,
            position,
        }
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

const DIR_ARR: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

impl Direction {
    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }

    fn oposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

impl Display for Direction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Direction::Up => write!(f, "Up"),
            Direction::Down => write!(f, "Down"),
            Direction::Left => write!(f, "Left"),
            Direction::Right => write!(f, "Right"),
        }
    }
}

type CostMap = HashMap<Direction, usize>;

struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
    mundane_positions: HashMap<Direction, (usize, usize)>,
    mundane_costs: HashMap<Direction, CostMap>,
}

impl Room {
    fn read_name<R: BufRead>(reader: &mut R) -> Result<char> {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let name = line
            .trim()
            .chars()
            .nth(6)
            .ok_or_else(|| anyhow!("Invalid room name"))?;
        Ok(name)
    }

    fn read_grid<R: BufRead>(reader: &mut R) -> Result<Vec<Vec<char>>> {
        let mut grid = Vec::new();
        let mut line = String::new();
        while let Result::Ok(bytes_read) = reader.read_line(&mut line) {
            if bytes_read == 0 || line.trim().is_empty() {
                break;
            }
            let row: Vec<char> = line.trim().chars().collect();
            grid.push(row);
            line.clear();
        }
        Ok(grid)
    }

    fn read_room<R: BufRead>(reader: &mut R) -> Result<Room> {
        let name = Room::read_name(reader)?;
        reader.read_line(&mut String::new())?; // Skip the empty line
        let recursive = Room::read_grid(reader)?;
        let mundane = Room::read_grid(reader)?;
        let mundane_positions = Room::get_doors(&mundane)?;
        let mundane_costs = Room::get_costs(&mundane, &mundane_positions)?;
        Ok(Room {
            name,
            recursive,
            mundane,
            mundane_positions,
            mundane_costs,
        })
    }

    fn print_room(&self, room_type: &str) {
        let grid = match room_type {
            "recursive" => &self.recursive,
            "mundane" => &self.mundane,
            _ => panic!("Unknown room type: {}", room_type),
        };
        for row in grid {
            println!("{}", row.iter().collect::<String>());
        }
    }

    fn print_mundane_positions(&self) {
        println!("Mundane positions for room '{}':", self.name);
        for (dir, pos) in &self.mundane_positions {
            println!("{:?}: {:?}", dir, pos);
        }
    }

    fn print_mundane_costs(&self) {
        println!("Mundane costs for room '{}':", self.name);
        for (dir, cost_map) in &self.mundane_costs {
            println!("{:?}:", dir);
            for (other_dir, cost) in cost_map {
                println!("  {:?}: {}", other_dir, cost);
            }
        }
    }

    fn get_doors(grid: &Vec<Vec<char>>) -> Result<HashMap<Direction, (usize, usize)>> {
        let mut doors = HashMap::new();
        let left_door = grid
            .iter()
            .enumerate()
            .find_map(|(i, row)| {
                row.get(0)
                    .and_then(|&c| if c == '.' { Some((i, 0usize)) } else { None })
            })
            .ok_or_else(|| anyhow!("Left door not found"))?;
        doors.insert(Direction::Left, left_door);

        let up_door = grid
            .get(0)
            .and_then(|row| {
                row.iter()
                    .enumerate()
                    .find_map(|(j, &c)| if c == '.' { Some((0usize, j)) } else { None })
            })
            .ok_or_else(|| anyhow!("Up door not found"))?;
        doors.insert(Direction::Up, up_door);

        let right_door = grid
            .iter()
            .enumerate()
            .find_map(|(i, row)| {
                row.last().and_then(|&c| {
                    if c == '.' {
                        Some((i, row.len() - 1))
                    } else {
                        None
                    }
                })
            })
            .ok_or_else(|| anyhow!("Right door not found"))?;
        doors.insert(Direction::Right, right_door);
        let down_door = grid
            .last()
            .and_then(|row| {
                row.iter().enumerate().find_map(|(j, &c)| {
                    if c == '.' {
                        Some((row.len() - 1, j))
                    } else {
                        None
                    }
                })
            })
            .ok_or_else(|| anyhow!("Down door not found"))?;
        doors.insert(Direction::Down, down_door);
        Ok(doors)
    }

    fn bfs_mundane(
        start: (usize, usize),
        target: (usize, usize),
        grid: &Vec<Vec<char>>,
    ) -> Option<usize> {
        let mut queue = std::collections::VecDeque::new();
        let mut visited = std::collections::HashSet::new();
        queue.push_back((start, 0));
        visited.insert(start);
        while let Some((current, distance)) = queue.pop_front() {
            if current == target {
                return Some(distance);
            }
            let directions = vec![
                (0isize, 1isize),  // Right
                (1isize, 0isize),  // Down
                (0isize, -1isize), // Left
                (-1isize, 0isize), // Up
            ];
            for (dx, dy) in directions {
                let new_x = current.0 as isize + dx;
                let new_y = current.1 as isize + dy;
                if new_x >= 0
                    && new_y >= 0
                    && new_x < grid.len() as isize
                    && new_y < grid[0].len() as isize
                {
                    let new_pos = (new_x as usize, new_y as usize);
                    if !visited.contains(&new_pos) && grid[new_pos.0][new_pos.1] != '#' {
                        visited.insert(new_pos);
                        queue.push_back((new_pos, distance + 1));
                    }
                }
            }
        }
        None
    }

    fn get_costs(
        grid: &Vec<Vec<char>>,
        positions: &HashMap<Direction, (usize, usize)>,
    ) -> Result<HashMap<Direction, CostMap>> {
        let mut costs = HashMap::new();
        for (dir, &mundane_pos) in positions {
            let mut cost_map = HashMap::new();
            for (other_dir, &other_mundane_pos) in positions {
                if dir != other_dir {
                    if let Some(cost) = Room::bfs_mundane(mundane_pos, other_mundane_pos, grid) {
                        cost_map.insert(*other_dir, cost);
                    }
                }
            }
            costs.insert(*dir, cost_map);
        }
        Ok(costs)
    }
}

fn get_side_points(from: Direction, room: &Room) -> Vec<(usize, usize)> {
    match from {
        Direction::Up => room.recursive[0]
            .iter()
            .enumerate()
            .map(|(j, _)| (0, j))
            .collect(),
        Direction::Left => room
            .recursive
            .iter()
            .enumerate()
            .map(|(i, _)| (i, 0))
            .collect(),
        Direction::Down => room.recursive[room.recursive.len() - 1]
            .iter()
            .enumerate()
            .map(|(j, _)| (room.recursive.len() - 1, j))
            .collect(),
        Direction::Right => room
            .recursive
            .iter()
            .enumerate()
            .map(|(i, row)| (i, row.len() - 1))
            .collect(),
    }
}

fn bfs_recursive(
    main_room: &Room,
    rooms_map: &HashMap<char, Room>,
    from: Direction,
    to: Direction,
    costs_map: &HashMap<&char, HashMap<Direction, CostMap>>,
) -> Option<usize> {
    let mut visited = HashSet::<(Direction, (usize, usize))>::new();
    let mut que = get_side_points(from, main_room)
        .iter()
        .map(|&pos| State::from(0, from, pos))
        .collect::<BinaryHeap<_>>();
    let required_positions = get_side_points(to, main_room)
        .iter()
        .map(|&pos| (to, pos))
        .collect::<HashSet<_>>();

    while let Some(state) = que.pop() {
        let (cost, direction, position) = (state.cost, state.direction, state.position);
        if visited.contains(&(direction, position)) {
            continue;
        }
        if required_positions.contains(&(direction, position)) {
            return Some(cost);
        }
        visited.insert((direction, position));
        let current_room_name = main_room.recursive[position.0][position.1];
        let empty_room = &HashMap::new();
        let empty_cost = &HashMap::new();
        let move_costs = costs_map
            .get(&current_room_name)
            .unwrap_or(&empty_room)
            .get(&direction)
            .unwrap_or(&empty_cost);
        // tries to move across room
        for (move_direction, move_cost) in move_costs {
            if visited.contains(&(*move_direction, position)) {
                continue;
            }
            let new_cost = cost + move_cost;
            que.push(State::from(new_cost, *move_direction, position));
        }
        // tries to move to sibling room
        let delta = direction.delta();
        let new_direction = direction.oposite();
        let (ni, nj) = (position.0 as isize + delta.0, position.1 as isize + delta.1);
        if ni < 0
            || nj < 0
            || main_room.recursive.len() as isize <= ni
            || main_room.recursive[0].len() as isize <= nj
        {
            continue;
        }
        let new_position = (ni as usize, nj as usize);
        que.push(State::from(cost + 1, new_direction, new_position))
    }

    None
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut reader = reader;
        let mut rooms_map = HashMap::new();
        while let Result::Ok(room) = Room::read_room(&mut reader) {
            println!("Read room: {}", room.name);
            println!(
                "Recursive grid size: {}x{}",
                room.recursive.len(),
                room.recursive[0].len()
            );
            room.print_room("recursive");
            println!(
                "mundane grid size: {}x{}",
                room.mundane.len(),
                room.mundane[0].len()
            );
            room.print_room("mundane");
            room.print_mundane_positions();
            room.print_mundane_costs();
            let mut empty_line = String::new();
            reader.read_line(&mut empty_line)?; // Skip the empty line between rooms
            println!("-----------------------------------");
            rooms_map.insert(room.name, room);
        }
        let mut costs_map = rooms_map
            .iter()
            .map(|(ch, x)| (ch, x.mundane_costs.clone()))
            .collect::<HashMap<&char, HashMap<Direction, CostMap>>>();
        for _ in 0..9 {
            let mut new_costs = HashMap::new();
            for (ch, room) in rooms_map.iter() {
                for from_direction in DIR_ARR.iter() {
                    for to_direction in DIR_ARR.iter() {
                        if from_direction == to_direction {
                            continue;
                        }
                        let result = bfs_recursive(
                            rooms_map.get(ch).unwrap(),
                            &rooms_map,
                            *from_direction,
                            *to_direction,
                            &costs_map,
                        );
                        if let Some(cost) = result {
                            let entry = new_costs.entry(ch).or_insert(HashMap::new());
                            let direction_entry =
                                (*entry).entry(*from_direction).or_insert(HashMap::new());
                            (*direction_entry).insert(*to_direction, cost);
                        }
                    }
                }
            }
            costs_map = new_costs;
        }
        println!("Check T: {:?}", costs_map.get(&'T'));

        let answer = *costs_map
            .get(&'T')
            .unwrap()
            .get(&Direction::Left)
            .unwrap()
            .get(&Direction::Right)
            .unwrap();
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(19472200, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    // println!("\n=== Part 2 ===");
    //
    // fn part2<R: BufRead>(reader: R) -> Result<usize> {
    //     Ok(0)
    // }
    //
    // assert_eq!(0, part2(BufReader::new(TEST.as_bytes()))?);
    //
    // let input_file = BufReader::new(File::open(INPUT_FILE)?);
    // let result = time_snippet!(part2(input_file)?);
    // println!("Result = {}", result);
    //endregion

    Ok(())
}
