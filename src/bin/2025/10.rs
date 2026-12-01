use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashSet, VecDeque};
use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "10"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"; // TODO: Add the test input

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct State {
    state: [bool; 32],
    size: usize,
}

impl State {
    fn new(size: usize) -> Self {
        return Self {
            state: [false; 32],
            size,
        };
    }

    fn toggle(&mut self, idx: usize) {
        self.state[idx] = !self.state[idx];
    }

    fn handle_button(&self, leds: &Vec<usize>) -> Self {
        let mut new_state = self.clone();
        for led in leds {
            new_state.toggle(*led);
        }
        return new_state;
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let leds =
            String::from_iter(
                self.state
                    .iter()
                    .take(self.size)
                    .map(|&x| if x { '#' } else { '.' }),
            );
        write!(f, "[{}]", leds)
    }
}

impl FromStr for State {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut size = 0;
        let mut state = [false; 32];
        for ch in s.chars() {
            match ch {
                '.' => {
                    size += 1;
                }
                '#' => {
                    state[size] = true;
                    size += 1;
                }
                _ => {}
            }
        }
        Ok(Self { size, state })
    }
}

#[derive(Eq, PartialEq, Hash, Clone, Copy)]
struct Joltage {
    state: [usize; 32],
    size: usize,
}

impl Joltage {
    fn new(size: usize) -> Self {
        Self {
            state: [0; 32],
            size,
        }
    }

    fn press(&mut self, idx: usize) {
        self.state[idx] += 1;
    }

    fn handle_button(&self, button: &Vec<usize>) -> Self {
        let mut new_joltage = self.clone();
        for idx in button {
            new_joltage.press(*idx);
        }
        new_joltage
    }
}

impl Display for Joltage {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let leds = self
            .state
            .iter()
            .take(self.size)
            .map(|&x| format!("{}", x))
            .collect::<Vec<_>>()
            .join(",");
        write!(f, "{{{}}}", leds)
    }
}

impl FromStr for Joltage {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut size = 0;
        let mut state = [0; 32];
        for item in s
            .trim_matches(|x| x == '}' || x == '{')
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
        {
            state[size] = item;
            size += 1;
        }
        Ok(Self { state, size })
    }
}

fn part1_handler(s: String) -> usize {
    let mut state = None;
    let mut buttons = vec![];
    for item in s.split(' ') {
        if item.starts_with('[') {
            state = Some(item.parse::<State>().unwrap());
        }
        if item.starts_with('(') {
            let button = item
                .trim_matches(|x| x == '(' || x == ')')
                .split(",")
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();
            buttons.push(button);
        }
        if item.starts_with('{') {}
    }
    let expected_state = state.unwrap();
    let mut que = VecDeque::new();
    let mut used_states = HashSet::new();
    que.push_back((0, State::new(expected_state.size)));
    while let Some((cnt, state)) = que.pop_front() {
        if state == expected_state {
            return cnt;
        }
        if used_states.contains(&state) {
            continue;
        }
        for button in buttons.iter() {
            let new_state = state.handle_button(button);
            que.push_back((cnt + 1, new_state));
        }
        used_states.insert(state);
    }
    0
}

fn part2_handler(s: String) -> usize {
    let mut state = None;
    let mut buttons = vec![];
    for item in s.split(' ') {
        if item.starts_with('[') {}
        if item.starts_with('(') {
            let button = item
                .trim_matches(|x| x == '(' || x == ')')
                .split(",")
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();
            buttons.push(button);
        }
        if item.starts_with('{') {
            state = Some(item.parse::<Joltage>().unwrap());
        }
    }
    let expected_state = state.unwrap();
    let mut que = VecDeque::new();
    let mut used_states = HashSet::new();
    que.push_back((0, Joltage::new(expected_state.size)));
    while let Some((cnt, state)) = que.pop_front() {
        if state == expected_state {
            return cnt;
        }
        if used_states.contains(&state) {
            continue;
        }
        used_states.insert(state);
        if expected_state
            .state
            .iter()
            .zip(state.state.iter())
            .any(|(&a, &b)| a < b)
        {
            continue;
        }

        for button in buttons.iter() {
            let new_state = state.handle_button(button);
            que.push_back((cnt + 1, new_state));
        }
    }
    0
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let answer = reader.lines().flatten().map(part1_handler).sum();
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(7, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let answer = reader.lines().flatten().map(part2_handler).sum();
        Ok(answer)
    }

    assert_eq!(33, part2(BufReader::new(TEST.as_bytes()))?);
    println!("Checked passed");
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
