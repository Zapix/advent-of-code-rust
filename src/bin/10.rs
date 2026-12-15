use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "10"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"; // TODO: Add the test input

const TEST_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
";

enum Cell {
    Crystal,
    Path,
    Robot,
    Shelter,
}

type Grid = Vec<Vec<Cell>>;

#[derive(Clone, Eq, PartialEq)]
struct State(usize, usize, Vec<(usize, usize)>); // (heuristic_cost, total_distance, robot_positions)

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        self.0.cmp(&other.0).then_with(|| self.1.cmp(&other.1))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn read_grid<R: BufRead>(reader: R) -> Result<Vec<Grid>> {
    let mut grids = Vec::new();
    let mut current_grid = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            if !current_grid.is_empty() {
                grids.push(current_grid);
                current_grid = Vec::new();
            }
        } else {
            let row: Vec<Cell> = line
                .chars()
                .map(|c| match c {
                    '#' => Cell::Crystal,
                    '.' => Cell::Path,
                    '@' => Cell::Robot,
                    'S' => Cell::Shelter,
                    _ => panic!("Unexpected character in grid: {}", c),
                })
                .collect();
            current_grid.push(row);
        }
    }
    if !current_grid.is_empty() {
        grids.push(current_grid);
    }
    Ok(grids)
}

fn find_robots_ans_shelters(grid: &Grid) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            match cell {
                Cell::Robot => robots.push((i, j)),
                Cell::Shelter => shelters.push((i, j)),
                _ => {}
            }
        }
    }
    (robots, shelters)
}

fn move_robot(
    grid: &Grid,
    robot_pos: (usize, usize),
    available_shelters: &HashSet<(usize, usize)>,
) -> Option<(usize, (usize, usize))> {
    let (start_i, start_j) = robot_pos;
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start_i, start_j, 0)); // (i, j, distance)
    visited.insert((start_i, start_j));
    while let Some((i, j, dist)) = queue.pop_front() {
        if available_shelters.contains(&(i, j)) {
            return Some((dist, (i, j))); // Found a shelter
        }
        // Explore neighbors (up, down, left, right)
        let neighbors = [
            (i.wrapping_sub(1), j), // Up
            (i + 1, j),             // Down
            (i, j.wrapping_sub(1)), // Left
            (i, j + 1),             // Right
        ];
        for &(ni, nj) in &neighbors {
            if ni < grid.len() && nj < grid[0].len() {
                if !visited.contains(&(ni, nj)) {
                    match grid[ni][nj] {
                        Cell::Robot | Cell::Path | Cell::Shelter => {
                            visited.insert((ni, nj));
                            queue.push_back((ni, nj, dist + 1));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    None // No shelter found
}

fn move_all_robots(grid: &mut Grid) -> usize {
    let (robots, shelters) = find_robots_ans_shelters(grid);
    let mut shelter_set: HashSet<(usize, usize)> = shelters.into_iter().collect();
    let mut robot_moves: Vec<usize> = Vec::new();
    for robot in robots {
        if let Some((dist, shelter_pos)) = move_robot(grid, robot, &shelter_set) {
            robot_moves.push(dist);
            // Move the robot to the shelter
            grid[robot.0][robot.1] = Cell::Path; // Clear old position
            grid[shelter_pos.0][shelter_pos.1] = Cell::Robot; // Move to shelter
            shelter_set.remove(&shelter_pos); // Remove the shelter from available shelters
        }
    }
    robot_moves.into_iter().sum() // Return total distance moved by all robots
}

fn step_robot(grid: &Grid, robot_pos: (usize, usize), delta: (i32, i32)) -> (usize, usize) {
    let (i, j) = robot_pos;
    let (ni, nj) = (i as i32 + delta.0, j as i32 + delta.1);
    if ni >= 0 && ni < grid.len() as i32 && nj >= 0 && nj < grid[0].len() as i32 {
        let ni = ni as usize;
        let nj = nj as usize;
        match grid[ni][nj] {
            Cell::Robot | Cell::Path | Cell::Shelter => (ni, nj),
            _ => (i, j), // Can't move into Crystal or Robot
        }
    } else {
        (i, j) // Out of bounds, stay in place
    }
}

fn position_hash(position: &Vec<(usize, usize)>) -> String {
    position
        .iter()
        .map(|&(i, j)| format!("{}:{}", i, j))
        .collect::<Vec<String>>()
        .join("|")
}

fn approximate_cost(
    grid: &Grid,
    robot_positions: &Vec<(usize, usize)>,
    shelters: &Vec<(usize, usize)>,
) -> usize {
    let shelter_set: HashSet<(usize, usize)> = shelters.iter().cloned().collect();
    // robot_positions
    //     .iter()
    //     .map(|&robot_pos| {
    //         let (dist, _) =
    //             move_robot(grid, robot_pos, &shelter_set).unwrap_or((usize::MAX, robot_pos));
    //         dist
    //     })
    //     .max()
    //     .unwrap_or(usize::MAX)
    robot_positions
        .iter()
        .zip(shelters.iter())
        .map(|(&(ri, rj), &(si, sj))| {
            (ri as isize - si as isize).abs() + (rj as isize - sj as isize).abs()
        })
        .max()
        .unwrap_or(isize::MAX) as usize
}

fn move_all_robots_together(grid: &Grid) -> Option<usize> {
    let (robots, shelters) = find_robots_ans_shelters(grid);
    let mut que = BinaryHeap::new(); // (total_distance, robot_positions)
    let mut visited = HashSet::new(); // To avoid revisiting the same robot positions
    que.push(Reverse(State(
        approximate_cost(&grid, &robots, &shelters),
        0,
        robots.clone(),
    )));
    while let Some(Reverse(State(_, total_distance, robot_positions))) = que.pop() {
        if robot_positions
            .iter()
            .zip(shelters.iter())
            .all(|(robot, shelter)| robot == shelter)
        {
            println!(
                "All robots reached shelters with total distance: {}",
                total_distance
            );
            return Some(total_distance); // All robots reached shelters
        }
        let hash = position_hash(&robot_positions);
        if visited.contains(&hash) {
            continue; // Already visited this configuration
        }
        visited.insert(hash);
        // Right, Down, Left, Up
        for delta in &[(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let new_positions = robot_positions
                .iter()
                .map(|&pos| step_robot(grid, pos, *delta))
                .collect();
            let new_hash = position_hash(&new_positions);
            if visited.contains(&new_hash) {
                continue; // Already visited this new configuration
            }
            que.push(Reverse(State(
                approximate_cost(&grid, &new_positions, &shelters) + total_distance + 1,
                total_distance + 1,
                new_positions,
            )));
        }
    }
    println!("No solution found for this grid.");
    None
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let grids = read_grid(reader)?;
        let answer = grids
            .into_iter()
            .map(|mut grid| move_all_robots(&mut grid))
            .fold(1, |acc, x| acc * x); // Multiply the results for all grids
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(48384, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let grids = read_grid(reader)?;
        let answer = grids
            .iter()
            .filter_map(|mut grid| move_all_robots_together(&mut grid))
            .map(|dist| {
                println!("Distance for grid: {}", dist);
                dist
            })
            .fold(1, |acc, x| acc * x); // Multiply the results for all grids
        Ok(answer)
    }

    assert_eq!(21 * 16 * 34, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
