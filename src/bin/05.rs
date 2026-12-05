use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "05"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum ButtonPress {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl ButtonPress {
    fn from_str(s: &str) -> Result<Self> {
        if s.starts_with('[') && s.ends_with(']') {
            let inner = &s[1..s.len() - 1];
            if inner == "oct" {
                return Ok(ButtonPress::Octal);
            } else if inner == "bksp" {
                return Ok(ButtonPress::Backspace);
            } else if let Some(rest) = inner.strip_prefix('*') {
                let n = rest.parse::<usize>()?;
                return Ok(ButtonPress::Multiply(n));
            } else if let Some(rest) = inner.strip_prefix('/') {
                let n = rest.parse::<usize>()?;
                return Ok(ButtonPress::Divide(n));
            } else if let Some(rest) = inner.split_once("->") {
                let from = rest.0.parse::<usize>()?;
                let to = rest.1.parse::<usize>()?;
                return Ok(ButtonPress::Replace(from, to));
            } else {
                let n = inner.parse::<usize>()?;
                return Ok(ButtonPress::Append(n));
            }
        }
        Err(anyhow!("Invalid button press format: {}", s))
    }

    fn apply(&self, value: String) -> Result<String> {
        let mut value = value;
        match self {
            ButtonPress::Append(n) => {
                if value == "0" {
                    value = n.to_string();
                } else {
                    value = format!("{}{}", value, n);
                }
            }
            ButtonPress::Multiply(n) => {
                let current = value.parse::<usize>()?;
                value = format!("{}", current * n);
            }
            ButtonPress::Divide(n) => {
                let current = value.parse::<usize>()?;
                value = format!("{}", current / n);
            }
            ButtonPress::Replace(from, to) => {
                value = value
                    .chars()
                    .map(|c| {
                        if c as usize - ('0' as usize) == *from {
                            to.to_string()
                        } else {
                            c.to_string()
                        }
                    })
                    .collect();
            }
            ButtonPress::Octal => {
                let current = value.parse::<usize>()?;
                value = format!("{:o}", current);
            }
            ButtonPress::Backspace => {
                value = if value.len() > 1 {
                    value[..value.len() - 1].to_string()
                } else {
                    "0".to_string()
                };
            }
        }
        Ok(value)
    }
}

fn apply_sequence(presses: &[ButtonPress]) -> Result<usize> {
    let mut value = "0".to_string();
    for press in presses {
        value = press.apply(value)?;
    }
    Ok(value.parse::<usize>()?)
}

type Base = usize;
type Depth = usize;

struct Variants {
    base: Base,
    depth: Depth,
    _current_depth: Depth,
    _current_value: Option<usize>,
}

impl Variants {
    fn new(base: Base, depth: Depth) -> Self {
        Variants {
            base,
            depth,
            _current_depth: 0,
            _current_value: None,
        }
    }
}

impl Iterator for Variants {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self._current_value.is_none() {
            self._current_depth = 1;
            self._current_value = Some(0);
            Some(vec![0; self._current_depth])
        } else if self._current_value == Some(self.base.pow(self._current_depth as u32) - 1) {
            if self._current_depth < self.depth {
                self._current_depth += 1;
                self._current_value = Some(0);
                Some(vec![0; self._current_depth])
            } else {
                None
            }
        } else {
            let mut value = self._current_value.unwrap() + 1;
            let mut result = vec![0; self._current_depth];
            for i in (0..self._current_depth).rev() {
                result[i] = value % self.base;
                value /= self.base;
            }
            self._current_value = Some(self._current_value.unwrap() + 1);
            Some(result)
        }
    }
}

fn get_actions<R: BufRead>(reader: R) -> Result<Vec<ButtonPress>> {
    reader
        .lines()
        .flatten()
        .collect::<String>()
        .split_whitespace()
        .map(|s| ButtonPress::from_str(s))
        .collect::<Result<Vec<_>>>()
}

const TEST: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
"; // TODO: Add the test input

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let actions = get_actions(reader)?;

        let mut array = Variants::new(actions.len(), 3)
            .into_iter()
            .map(|variant| {
                let presses = variant
                    .iter()
                    .map(|&i| actions[i].clone())
                    .collect::<Vec<_>>();
                apply_sequence(&presses)
            })
            .collect::<Result<HashSet<_>>>()?
            .into_iter()
            .collect::<Vec<_>>();

        array.sort_unstable();
        println!("Unique results: {:?}", array);

        Ok(array.iter().sum())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(4268, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let actions = get_actions(reader)?;
        let mut reached_values = HashSet::new();
        reached_values.insert(0usize);
        let mut strings_1 = vec!["0".to_string()];
        let mut strings_2: Vec<String> = Vec::new();
        let mut current: &mut Vec<String> = &mut strings_1;
        let mut next: &mut Vec<String> = &mut strings_2;
        while current.len() > 0 {
            next.clear();
            for s in current.iter() {
                for press in actions.iter() {
                    let new_s = press.apply(s.clone())?;
                    let new_value = new_s.parse::<usize>()?;
                    if new_s.len() > 4 || reached_values.contains(&new_value) {
                        continue;
                    }
                    reached_values.insert(new_value);
                    next.push(new_s);
                }
            }
            std::mem::swap(&mut current, &mut next);
        }
        Ok(reached_values.iter().sum())
    }

    assert_eq!(35332647, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_button_press_from_str() {
        assert_eq!(
            ButtonPress::from_str("[9]").unwrap(),
            ButtonPress::Append(9)
        );
        assert_eq!(
            ButtonPress::from_str("[*9]").unwrap(),
            ButtonPress::Multiply(9)
        );
        assert_eq!(
            ButtonPress::from_str("[/2]").unwrap(),
            ButtonPress::Divide(2)
        );
        assert_eq!(
            ButtonPress::from_str("[1->9]").unwrap(),
            ButtonPress::Replace(1, 9)
        );
        assert_eq!(ButtonPress::from_str("[oct]").unwrap(), ButtonPress::Octal);
        assert_eq!(
            ButtonPress::from_str("[bksp]").unwrap(),
            ButtonPress::Backspace
        );
    }

    #[test]
    fn test_apply_sequence() {
        let actions = get_actions(BufReader::new("[9] [*9] [1->9]".as_bytes())).unwrap();
        let result = apply_sequence(&actions).unwrap();
        assert_eq!(result, 89, "Expected result to be 89, got {}", result);
    }
}
