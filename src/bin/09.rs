use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashSet, VecDeque};
use std::fmt::Display;
use std::fs::File;
use std::io::prelude::*;
use std::io::{BufRead, BufReader};
use std::thread::sleep;
use std::time::Duration;

const DAY: &str = "09"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."; // TODO: Add the test input

const TEST_SMALL: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

#[derive(Clone, Copy, Eq, PartialEq)]
enum Cell {
    Obstruction,
    Damaged,
    VerticalTrace,   // |
    HorizontalTrace, // -
    RightDownTrace,  // F
    LeftDownTrace,   // 7
    RightUpTrace,    // L
    LeftUpTrace,     // J
}

impl Cell {
    fn cost(&self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::VerticalTrace => 2,
            Cell::HorizontalTrace => 3,
            Cell::RightDownTrace => 5,
            Cell::LeftDownTrace => 7,
            Cell::RightUpTrace => 11,
            Cell::LeftUpTrace => 13,
        }
    }

    fn top_connection(&self) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::VerticalTrace => Some(true),
            Cell::HorizontalTrace => Some(false),
            Cell::RightDownTrace => Some(false),
            Cell::LeftDownTrace => Some(false),
            Cell::RightUpTrace => Some(true),
            Cell::LeftUpTrace => Some(true),
        }
    }

    fn bottom_connection(&self) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::VerticalTrace => Some(true),
            Cell::HorizontalTrace => Some(false),
            Cell::RightDownTrace => Some(true),
            Cell::LeftDownTrace => Some(true),
            Cell::RightUpTrace => Some(false),
            Cell::LeftUpTrace => Some(false),
        }
    }

    fn left_connection(&self) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::VerticalTrace => Some(false),
            Cell::HorizontalTrace => Some(true),
            Cell::RightDownTrace => Some(false),
            Cell::LeftDownTrace => Some(true),
            Cell::RightUpTrace => Some(false),
            Cell::LeftUpTrace => Some(true),
        }
    }

    fn right_connection(&self) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::VerticalTrace => Some(false),
            Cell::HorizontalTrace => Some(true),
            Cell::RightDownTrace => Some(true),
            Cell::LeftDownTrace => Some(false),
            Cell::RightUpTrace => Some(true),
            Cell::LeftUpTrace => Some(false),
        }
    }

    fn follow_connection(&self) -> Vec<(i32, i32)> {
        match self {
            Cell::Obstruction => vec![],
            Cell::Damaged => vec![],
            Cell::VerticalTrace => vec![(-1, 0), (1, 0)],
            Cell::HorizontalTrace => vec![(0, -1), (0, 1)],
            Cell::RightDownTrace => vec![(1, 0), (0, 1)],
            Cell::LeftDownTrace => vec![(1, 0), (0, -1)],
            Cell::RightUpTrace => vec![(-1, 0), (0, 1)],
            Cell::LeftUpTrace => vec![(-1, 0), (0, -1)],
        }
    }

    fn can_propse(&self, grid: &[Vec<Cell>], i: usize, j: usize) -> bool {
        match self {
            Cell::Damaged => false,
            Cell::Obstruction => false,
            Cell::VerticalTrace => {
                match (
                    get_cell(grid, i, j, -1, 0).bottom_connection(),
                    get_cell(grid, i, j, 1, 0).top_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
            Cell::HorizontalTrace => {
                match (
                    get_cell(grid, i, j, 0, -1).right_connection(),
                    get_cell(grid, i, j, 0, 1).left_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
            Cell::RightDownTrace => {
                match (
                    get_cell(grid, i, j, 1, 0).top_connection(),
                    get_cell(grid, i, j, 0, 1).left_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
            Cell::LeftDownTrace => {
                match (
                    get_cell(grid, i, j, 1, 0).top_connection(),
                    get_cell(grid, i, j, 0, -1).right_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
            Cell::RightUpTrace => {
                match (
                    get_cell(grid, i, j, -1, 0).bottom_connection(),
                    get_cell(grid, i, j, 0, 1).left_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
            Cell::LeftUpTrace => {
                match (
                    get_cell(grid, i, j, -1, 0).bottom_connection(),
                    get_cell(grid, i, j, 0, -1).right_connection(),
                ) {
                    (Some(true), Some(true)) => true,
                    (Some(true), None) => true,
                    (None, Some(true)) => true,
                    _ => false,
                }
            }
        }
    }

    fn is_connected(&self, grid: &[Vec<Cell>], i: usize, j: usize) -> bool {
        match self {
            Cell::Damaged => false,
            Cell::Obstruction => false,
            Cell::VerticalTrace => {
                get_cell(grid, i, j, -1, 0).bottom_connection() == Some(true)
                    && get_cell(grid, i, j, 1, 0).top_connection() == Some(true)
            }
            Cell::HorizontalTrace => {
                get_cell(grid, i, j, 0, -1).right_connection() == Some(true)
                    && get_cell(grid, i, j, 0, 1).left_connection() == Some(true)
            }
            Cell::RightDownTrace => {
                get_cell(grid, i, j, 1, 0).top_connection() == Some(true)
                    && get_cell(grid, i, j, 0, 1).left_connection() == Some(true)
            }
            Cell::LeftDownTrace => {
                get_cell(grid, i, j, 1, 0).top_connection() == Some(true)
                    && get_cell(grid, i, j, 0, -1).right_connection() == Some(true)
            }
            Cell::RightUpTrace => {
                get_cell(grid, i, j, -1, 0).bottom_connection() == Some(true)
                    && get_cell(grid, i, j, 0, 1).left_connection() == Some(true)
            }
            Cell::LeftUpTrace => {
                get_cell(grid, i, j, -1, 0).bottom_connection() == Some(true)
                    && get_cell(grid, i, j, 0, -1).right_connection() == Some(true)
            }
        }
    }

    fn directions(&self) -> Vec<(i32, i32)> {
        match self {
            Cell::Obstruction => vec![],
            Cell::Damaged => vec![],
            Cell::VerticalTrace => vec![(-1, 0), (1, 0)],
            Cell::HorizontalTrace => vec![(0, -1), (0, 1)],
            Cell::RightDownTrace => vec![(1, 0), (0, 1)],
            Cell::LeftDownTrace => vec![(1, 0), (0, -1)],
            Cell::RightUpTrace => vec![(-1, 0), (0, 1)],
            Cell::LeftUpTrace => vec![(-1, 0), (0, -1)],
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Obstruction,
            '.' => Cell::Damaged,
            '|' => Cell::VerticalTrace,
            '-' => Cell::HorizontalTrace,
            'F' => Cell::RightDownTrace,
            '7' => Cell::LeftDownTrace,
            'L' => Cell::RightUpTrace,
            'J' => Cell::LeftUpTrace,
            _ => panic!("Invalid cell character: {}", c),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Cell::Obstruction => '#',
            Cell::Damaged => '.',
            Cell::VerticalTrace => '|',
            Cell::HorizontalTrace => '-',
            Cell::RightDownTrace => 'F',
            Cell::LeftDownTrace => '7',
            Cell::RightUpTrace => 'L',
            Cell::LeftUpTrace => 'J',
        };
        write!(f, "{}", c)
    }
}

type Grid = Vec<Vec<Cell>>;

fn read_grid<R: BufRead>(reader: R) -> Result<Vec<Vec<Cell>>> {
    let mut grid = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let row: Vec<Cell> = line.chars().map(Cell::from).collect();
        grid.push(row);
    }
    Ok(grid)
}

fn format_grid(grid: &[Vec<Cell>]) -> String {
    grid.iter()
        .map(|row| row.iter().map(|cell| cell.to_string()).collect::<String>())
        .collect::<Vec<String>>()
        .join("\n")
}

fn print_gid(grid: &[Vec<Cell>]) {
    println!("{}", format_grid(grid));
}

fn print_colored(grid: &[Vec<Cell>], visited: &HashSet<(usize, usize)>) -> Result<()> {
    let mut t = term::stdout().ok_or_else(|| anyhow!("Failed to get terminal stdout"))?;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            let cell = &grid[i][j];
            if visited.contains(&(i, j)) {
                t.fg(term::color::GREEN)?;
            } else {
                t.fg(term::color::WHITE)?;
            }
            write!(t, "{}", cell)?;
        }
        writeln!(t)?;
    }
    t.reset()?;
    Ok(())
}

fn clear_colored(grid: &[Vec<Cell>]) -> Result<()> {
    let mut t = term::stdout().ok_or_else(|| anyhow!("Failed to get terminal stdout"))?;
    for i in 0..grid.len() {
        t.carriage_return()?;
        t.delete_line()?;
        t.cursor_up()?;
    }
    Ok(())
}

fn wait_for_next() -> Result<()> {
    // let mut input = String::new();
    // let stdin = std::io::stdin();
    // let mut handle = stdin.lock();
    // handle.read_line(&mut input)?;
    // let mut t = term::stdout().ok_or_else(|| anyhow!("Failed to get terminal stdout"))?;
    // t.delete_line()?;
    // t.cursor_up()?;
    // Ok(())
    sleep(Duration::from_millis(100));
    Ok(())
}

fn trace_path(grid: &[Vec<Cell>], start: (usize, usize)) -> Vec<(usize, usize)> {
    let mut path = Vec::new();
    let mut visited = HashSet::<(usize, usize)>::new();
    let mut que = VecDeque::<(usize, usize)>::from([start]);
    print_colored(grid, &visited).unwrap();
    wait_for_next();
    while let Some((i, j)) = que.pop_front() {
        if visited.contains(&(i, j)) {
            continue;
        }
        visited.insert((i, j));
        path.push((i, j));
        clear_colored(grid).unwrap();
        print_colored(grid, &visited).unwrap();
        wait_for_next();
        let cell = &grid[i][j];
        for (dx, dy) in cell.follow_connection() {
            if dx < 0 && i == 0 || dy < 0 && j == 0 {
                continue;
            }
            let ni = (i as i32 + dx) as usize;
            let nj = (j as i32 + dy) as usize;
            if visited.contains(&(ni, nj)) {
                continue;
            }
            match get_cell(grid, i, j, dx, dy) {
                Cell::Obstruction => continue,
                Cell::Damaged => {
                    return path;
                }
                _ => {
                    que.push_back((ni, nj));
                    break;
                }
            }
        }
    }
    path
}

fn compute_total_cost(grid: &[Vec<Cell>]) -> usize {
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(move |(j, cell)| ((i + 1) + j * 1000) * cell.cost())
        })
        .sum()
}

fn get_cell(grid: &[Vec<Cell>], i: usize, j: usize, dx: i32, dy: i32) -> Cell {
    if dx < 0 && i == 0 || dy < 0 && j == 0 {
        return Cell::Obstruction;
    }
    let ni = (i as i32 + dx) as usize;
    let nj = (j as i32 + dy) as usize;
    if ni < grid.len() && nj < grid[ni].len() {
        grid[ni][nj]
    } else {
        Cell::Obstruction
    }
}

fn decide_repare(grid: &Vec<Vec<Cell>>, i: usize, j: usize) -> Option<Cell> {
    let cell = &grid[i][j];
    match cell {
        Cell::Damaged => match (
            get_cell(grid, i, j, -1, 0).bottom_connection(),
            get_cell(grid, i, j, 0, -1).right_connection(),
            get_cell(grid, i, j, 1, 0).top_connection(),
            get_cell(grid, i, j, 0, 1).left_connection(),
        ) {
            (Some(true), Some(true), _, _) => Some(Cell::LeftUpTrace),
            (Some(true), _, Some(true), _) => Some(Cell::VerticalTrace),
            (Some(true), _, _, Some(true)) => Some(Cell::RightUpTrace),
            (_, Some(true), Some(true), _) => Some(Cell::LeftDownTrace),
            (_, Some(true), _, Some(true)) => Some(Cell::HorizontalTrace),
            (_, _, Some(true), Some(true)) => Some(Cell::RightDownTrace),
            (Some(false), Some(false), _, _) => Some(Cell::RightDownTrace),
            (Some(false), _, Some(false), _) => Some(Cell::HorizontalTrace),
            (Some(false), _, _, Some(false)) => Some(Cell::LeftDownTrace),
            (_, Some(false), Some(false), _) => Some(Cell::RightUpTrace),
            (_, Some(false), _, Some(false)) => Some(Cell::VerticalTrace),
            (_, _, Some(false), Some(false)) => Some(Cell::LeftUpTrace),
            _ => None,
        },
        _ => None,
    }
}

fn repare_grid_step(grid: &mut Vec<Vec<Cell>>) -> bool {
    let mut changed = false;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            let cell = &grid[i][j];
            match cell {
                Cell::Damaged => match decide_repare(grid, i, j) {
                    Some(new_cell) => {
                        grid[i][j] = new_cell;
                        changed = true;
                    }
                    None => {}
                },
                _ => {}
            }
        }
    }
    changed
}

fn propse_cells(grid: &Vec<Vec<Cell>>, i: usize, j: usize) -> Vec<Cell> {
    [
        Cell::VerticalTrace,
        Cell::HorizontalTrace,
        Cell::RightDownTrace,
        Cell::LeftDownTrace,
        Cell::RightUpTrace,
        Cell::LeftUpTrace,
    ]
    .iter()
    .filter(|cell| cell.can_propse(grid, i, j))
    .cloned()
    .collect()
}

fn propse_cells_v2(dx: i32, dy: i32) -> Vec<Cell> {
    match (dx, dy) {
        (-1, 0) => vec![Cell::VerticalTrace, Cell::LeftUpTrace, Cell::RightUpTrace],
        (1, 0) => vec![
            Cell::VerticalTrace,
            Cell::LeftDownTrace,
            Cell::RightDownTrace,
        ],
        (0, -1) => vec![
            Cell::HorizontalTrace,
            Cell::LeftDownTrace,
            Cell::LeftUpTrace,
        ],
        (0, 1) => vec![
            Cell::HorizontalTrace,
            Cell::RightDownTrace,
            Cell::RightUpTrace,
        ],
        _ => vec![],
    }
}

fn first_trace(grid: &[Vec<Cell>]) -> Option<(usize, usize)> {
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != Cell::Obstruction && grid[i][j] != Cell::Damaged {
                return Some((i, j));
            }
        }
    }
    None
}

fn check_grid(grid: &Vec<Vec<Cell>>) -> bool {
    let (start_i, start_j) = match first_trace(grid) {
        Some(pos) => pos,
        None => return false,
    };
    let mut visited = HashSet::<(usize, usize)>::new();
    let mut que = VecDeque::<(usize, usize)>::from([(start_i, start_j)]);
    while let Some((i, j)) = que.pop_front() {
        if visited.contains(&(i, j)) {
            continue;
        }
        let cell = &grid[i][j];
        if !cell.is_connected(grid, i, j) {
            return false;
        }
        visited.insert((i, j));
        for (dx, dy) in cell.follow_connection() {
            if dx < 0 && i == 0 || dy < 0 && j == 0 {
                continue;
            }
            let ni = (i as i32 + dx) as usize;
            let nj = (j as i32 + dy) as usize;
            if visited.contains(&(ni, nj)) {
                continue;
            }
            match get_cell(grid, i, j, dx, dy) {
                Cell::Obstruction => continue,
                Cell::Damaged => {
                    return false;
                }
                _ => {
                    que.push_back((ni, nj));
                    break;
                }
            }
        }
    }
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            match grid[i][j] {
                Cell::Obstruction => continue,
                Cell::Damaged => {
                    return false;
                }
                _ => {
                    if !visited.contains(&(i, j)) {
                        return false;
                    }
                }
            }
        }
    }
    println!("All cells are connected and no damaged cells remain.");
    trace_path(grid, (start_i, start_j));
    true
}

fn dfs(grid: &mut Vec<Vec<Cell>>, damaged_cells: &mut Vec<(usize, usize)>) -> bool {
    if damaged_cells.is_empty() {
        return check_grid(grid);
    }
    let (i, j) = damaged_cells.pop().unwrap();
    for cell in propse_cells(grid, i, j) {
        grid[i][j] = cell;
        if dfs(grid, damaged_cells) {
            return true;
        }
        grid[i][j] = Cell::Damaged;
    }
    damaged_cells.push((i, j));
    false
}

// ===================== Early checks for dfs_v2 =====================

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
/// Full region check is O(N), so it runs only every N steps (64 was fastest).
const REGION_CHECK_EVERY: usize = 64;

/// Neighbour of `p` in direction `d`, or None if it falls off the grid.
fn neighbor(grid: &[Vec<Cell>], p: (usize, usize), d: (i32, i32)) -> Option<(usize, usize)> {
    let ni = p.0 as i32 + d.0;
    let nj = p.1 as i32 + d.1;
    if ni < 0 || nj < 0 {
        return None;
    }
    let (ni, nj) = (ni as usize, nj as usize);
    (ni < grid.len() && nj < grid[ni].len()).then_some((ni, nj))
}

/// Can this cell still use direction `d`? Damaged = any direction is still open.
fn allows(cell: Cell, d: (i32, i32)) -> bool {
    match cell {
        Cell::Obstruction => false,
        Cell::Damaged => true,
        _ => cell.follow_connection().contains(&d),
    }
}

/// Could cell `c` still be linked to its neighbour in direction `d`?
/// The neighbour must allow the reverse direction and be either unvisited
/// or one of the two open ends of the path (`current` or `start`).
fn can_link(
    grid: &[Vec<Cell>],
    visited: &HashSet<(usize, usize)>,
    start: (usize, usize),
    current: (usize, usize),
    c: (usize, usize),
    d: (i32, i32),
) -> bool {
    let Some(n) = neighbor(grid, c, d) else {
        return false;
    };
    if visited.contains(&n) && n != current && n != start {
        return false; // interior of the path: already has both connections
    }
    allows(grid[c.0][c.1], d) && allows(grid[n.0][n.1], (-d.0, -d.1))
}

/// Dead-end check for one unvisited cell: it needs 2 possible links.
/// A fixed trace needs both of its own directions to be linkable.
fn is_dead(
    grid: &[Vec<Cell>],
    visited: &HashSet<(usize, usize)>,
    start: (usize, usize),
    current: (usize, usize),
    c: (usize, usize),
) -> bool {
    let cell = grid[c.0][c.1];
    match cell {
        Cell::Obstruction => false,
        Cell::Damaged => {
            DIRS.iter()
                .filter(|&&d| can_link(grid, visited, start, current, c, d))
                .count()
                < 2
        }
        _ => cell
            .follow_connection()
            .into_iter()
            .any(|d| !can_link(grid, visited, start, current, c, d)),
    }
}

/// Local check, O(1): when the path moves `from` -> `current`, `from` becomes
/// interior, so only its unvisited neighbours can have lost a possible link.
fn neighbors_dead(
    grid: &[Vec<Cell>],
    visited: &HashSet<(usize, usize)>,
    start: (usize, usize),
    current: (usize, usize),
    from: (usize, usize),
) -> bool {
    DIRS.iter()
        .filter_map(|&d| neighbor(grid, from, d))
        .filter(|n| !visited.contains(n))
        .any(|n| is_dead(grid, visited, start, current, n))
}

/// Global check, O(N): every unvisited loop cell must be reachable from the
/// path's open end `current`. Otherwise the path has walled off a region.
fn region_split(
    grid: &[Vec<Cell>],
    visited: &HashSet<(usize, usize)>,
    current: (usize, usize),
    loop_cells: usize,
) -> bool {
    let unvisited = loop_cells - visited.len();
    if unvisited == 0 {
        return false;
    }
    let mut seen = vec![vec![false; grid[0].len()]; grid.len()];
    let mut stack = Vec::new();
    for d in DIRS {
        if let Some(n) = neighbor(grid, current, d) {
            if !visited.contains(&n)
                && allows(grid[current.0][current.1], d)
                && allows(grid[n.0][n.1], (-d.0, -d.1))
            {
                seen[n.0][n.1] = true;
                stack.push(n);
            }
        }
    }
    let mut reached = 0;
    while let Some(c) = stack.pop() {
        reached += 1;
        for d in DIRS {
            if let Some(n) = neighbor(grid, c, d) {
                if !seen[n.0][n.1]
                    && !visited.contains(&n)
                    && allows(grid[c.0][c.1], d)
                    && allows(grid[n.0][n.1], (-d.0, -d.1))
                {
                    seen[n.0][n.1] = true;
                    stack.push(n);
                }
            }
        }
    }
    reached < unvisited
}

fn dfs_v2(
    grid: &mut Vec<Vec<Cell>>,
    visited: &mut HashSet<(usize, usize)>,
    obstacles_count: usize,
    start: Option<(usize, usize)>,
    from: Option<(usize, usize)>,
    current: (usize, usize),
) -> bool {
    let mut start = start;
    if start.is_none() {
        start = Some(current);
    } else {
        if current == start.unwrap() && visited.len() > 1 {
            return grid.len() * grid[0].len() - visited.len() == obstacles_count;
        }
    }
    if visited.contains(&current) {
        return false;
    }
    if grid[current.0][current.1] == Cell::Obstruction {
        return false;
    }
    visited.insert(current);
    if let Some(f) = from {
        let s = start.unwrap();
        let loop_cells = grid.len() * grid[0].len() - obstacles_count;
        if neighbors_dead(grid, visited, s, current, f)
            || (visited.len() % REGION_CHECK_EVERY == 0
                && region_split(grid, visited, current, loop_cells))
        {
            visited.remove(&current);
            return false;
        }
    }
    match grid[current.0][current.1] {
        Cell::Obstruction => {
            return false;
        }
        Cell::Damaged => {
            let propsed_cells = if let Some((dx, dy)) =
                from.map(|(fx, fy)| (fx as i32 - current.0 as i32, fy as i32 - current.1 as i32))
            {
                propse_cells_v2(dx, dy)
            } else {
                propse_cells(grid, current.0, current.1)
            };
            for cell in propsed_cells {
                grid[current.0][current.1] = cell;
                for (dx, dy) in cell.follow_connection() {
                    if dx < 0 && current.0 == 0 || dy < 0 && current.1 == 0 {
                        continue;
                    }
                    let ni = (current.0 as i32 + dx) as usize;
                    let nj = (current.1 as i32 + dy) as usize;
                    if ni >= grid.len() || nj >= grid[ni].len() {
                        continue;
                    }
                    if from.is_some() && (ni, nj) == from.unwrap() {
                        continue;
                    }
                    if !grid[ni][nj].follow_connection().contains(&(-dx, -dy))
                        && grid[ni][nj] != Cell::Damaged
                    {
                        continue;
                    }
                    if dfs_v2(
                        grid,
                        visited,
                        obstacles_count,
                        start,
                        Some(current),
                        (ni, nj),
                    ) {
                        return true;
                    }
                }
                grid[current.0][current.1] = Cell::Damaged;
            }
        }
        _ => {
            for (dx, dy) in grid[current.0][current.1].follow_connection() {
                if dx < 0 && current.0 == 0 || dy < 0 && current.1 == 0 {
                    continue;
                }
                let ni = (current.0 as i32 + dx) as usize;
                let nj = (current.1 as i32 + dy) as usize;
                if from.is_some() && (ni, nj) == from.unwrap() {
                    continue;
                }
                if !grid[ni][nj].follow_connection().contains(&(-dx, -dy))
                    && grid[ni][nj] != Cell::Damaged
                {
                    continue;
                }
                if dfs_v2(
                    grid,
                    visited,
                    obstacles_count,
                    start,
                    Some(current),
                    (ni, nj),
                ) {
                    return true;
                }
                break;
            }
        }
    }
    visited.remove(&current);
    false
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut grid = read_grid(reader)?;
        let mut changed = true;

        while changed {
            changed = repare_grid_step(&mut grid);
        }
        Ok(compute_total_cost(&grid))
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(1853455, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut grid = read_grid(reader)?;
        let mut changed = true;

        while changed {
            changed = repare_grid_step(&mut grid);
        }
        let mut damaged_cells = Vec::<(usize, usize)>::new();
        let mut start_cell = None;
        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j] == Cell::Damaged {
                    damaged_cells.push((i, j));
                } else if start_cell.is_none() && grid[i][j] != Cell::Obstruction {
                    start_cell = Some((i, j));
                }
            }
        }
        let mut obstacles_count = 0;
        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j] == Cell::Obstruction {
                    obstacles_count += 1;
                }
            }
        }
        let mut visited = HashSet::<(usize, usize)>::new();
        ensure!(
            dfs_v2(
                &mut grid,
                &mut visited,
                obstacles_count,
                None,
                None,
                start_cell.unwrap(),
            ),
            "no loop through all cells found"
        );
        // trace_path(&grid, start_cell.unwrap());

        println!("\n\n");
        println!(
            "Total cost of the repaired grid: {}",
            compute_total_cost(&grid)
        );
        Ok(compute_total_cost(&grid))
    }

    //part2(BufReader::new(TEST.as_bytes()))?;
    //part2(BufReader::new(TEST_SMALL.as_bytes()))?;
    //part2(BufReader::new(File::open(INPUT_FILE)?))?;
    assert_eq!(662985, part2(BufReader::new(TEST_SMALL.as_bytes()))?);
    assert_eq!(2663193, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}

const TINY_GRID: &str = "\
F-7
|#|
L-J
";

const FULL_CONNECTION_GRID: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_cell_cost() {
        assert_eq!(Cell::Obstruction.cost(), 0);
        assert_eq!(Cell::Damaged.cost(), 0);
        assert_eq!(Cell::VerticalTrace.cost(), 2);
        assert_eq!(Cell::HorizontalTrace.cost(), 3);
        assert_eq!(Cell::RightDownTrace.cost(), 5);
        assert_eq!(Cell::LeftDownTrace.cost(), 7);
        assert_eq!(Cell::RightUpTrace.cost(), 11);
        assert_eq!(Cell::LeftUpTrace.cost(), 13);
    }

    fn test_compute_total_cost() {
        assert_eq!(
            compute_total_cost(&read_grid(BufReader::new(TINY_GRID.as_bytes())).unwrap()),
            50104
        );
    }

    fn tet_full_connection_grid() {
        assert_eq!(
            compute_total_cost(
                &read_grid(BufReader::new(FULL_CONNECTION_GRID.as_bytes())).unwrap()
            ),
            2663193
        );
    }
}
