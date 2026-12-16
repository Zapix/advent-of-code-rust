use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{BTreeSet, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::RangeInclusive;

const DAY: &str = "11"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

trait ExtraRangeInclusive {
    fn contains(&self, value: &i128) -> bool;

    fn is_overlapping(&self, other: &RangeInclusive<i128>) -> bool;

    fn split_with_overlapping(
        &self,
        other: &RangeInclusive<i128>,
    ) -> Option<Vec<RangeInclusive<i128>>>;
}

impl ExtraRangeInclusive for RangeInclusive<i128> {
    fn contains(&self, value: &i128) -> bool {
        self.start() <= value && value <= self.end()
    }

    fn is_overlapping(&self, other: &RangeInclusive<i128>) -> bool {
        self.contains(other.start())
            || self.contains(other.end())
            || other.contains(self.start())
            || other.contains(self.end())
    }

    fn split_with_overlapping(
        &self,
        other: &RangeInclusive<i128>,
    ) -> Option<Vec<RangeInclusive<i128>>> {
        if !self.is_overlapping(other) {
            return None;
        }
        let mut unsorted_ranges = vec![self, other];
        unsorted_ranges.sort_by(|a, b| a.start().cmp(b.start()).then(a.end().cmp(b.end())));
        let unsorted_ranges = unsorted_ranges;
        let a = unsorted_ranges[0];
        let b = unsorted_ranges[1];
        let mut result = vec![];
        if a.start() <= b.start() && b.start() <= a.end() && a.end() <= b.end() {
            result = vec![
                *a.start()..=(b.start().saturating_sub(1)),
                *b.start()..=*a.end(),
                (a.end().saturating_add(1))..=*b.end(),
            ];
        }
        if a.start() <= b.start() && b.start() <= b.end() && b.end() <= a.end() {
            result = vec![
                *a.start()..=(b.start().saturating_sub(-1)),
                *b.start()..=*b.end(),
                (b.end().saturating_add(1))..=*a.end(),
            ];
        }
        Some(result)
    }
}

fn split_overlapping_ranges(
    a: RangeInclusive<i128>,
    a_cnt: usize,
    b: RangeInclusive<i128>,
    b_cnt: usize,
) -> Vec<(RangeInclusive<i128>, usize)> {
    if !a.is_overlapping(&b) {
        return vec![(a, a_cnt), (b, b_cnt)];
    }
    let (a, a_cnt, b, b_cnt) = if a.start().cmp(b.start()).then_with(|| a.end().cmp(b.end()))
        == std::cmp::Ordering::Less
    {
        (a, a_cnt, b, b_cnt)
    } else {
        (b, b_cnt, a, a_cnt)
    };
    if a.start() == b.start() && a.end() == b.end() {
        return vec![(a, a_cnt + b_cnt)];
    } else if a.start() == b.start() {
        return vec![
            (*a.start()..=*(a.end().min(b.end())), a_cnt + b_cnt),
            (
                a.end().min(b.end()).saturating_add(1)..=*(a.end().max(b.end())),
                if a.end() > b.end() { a_cnt } else { b_cnt },
            ),
        ];
    } else if b.end() == a.end() {
        return vec![
            (
                *a.start().min(b.start())..=*(a.start().max(b.start())),
                if a.start() < b.start() { a_cnt } else { b_cnt },
            ),
            (
                a.start().max(b.start()).saturating_add(1)..=*(a.end()),
                a_cnt + b_cnt,
            ),
        ];
    } else if b.start() < a.start() && a.start() <= b.end() && b.end() < a.end() {
        return vec![
            (*b.start()..=a.start().saturating_sub(1), b_cnt),
            (*a.start()..=*b.end(), a_cnt + b_cnt),
            (b.end().saturating_add(1)..=*a.end(), a_cnt),
        ];
    } else if a.start() < b.start() && b.start() <= a.end() && a.end() < b.end() {
        return vec![
            (*a.start()..=b.start().saturating_sub(1), a_cnt),
            (*b.start()..=*a.end(), a_cnt + b_cnt),
            (a.end().saturating_add(1)..=*b.end(), b_cnt),
        ];
    } else if a.start() < b.start() && b.start() <= b.end() && b.end() < a.end() {
        return vec![
            (*a.start()..=b.start().saturating_sub(1), a_cnt),
            (*b.start()..=*b.end(), a_cnt + b_cnt),
            (b.end().saturating_add(1)..=*a.end(), a_cnt),
        ];
    }
    panic!("Unexpected overlapping ranges: {:?} and {:?}", a, b);
}

#[derive(Debug, Clone)]
enum Instruction {
    Add(i128),
    SubFrom(i128),
    GreaterThen(i128, Box<Instruction>),
    LesserThen(i128, Box<Instruction>),
}

impl Instruction {
    pub fn from_line(input: &str) -> Result<Self> {
        let mut input = input.trim();
        if let Some(input) = input.strip_prefix("acc = ") {
            Self::from_shorten_line(input)
        } else {
            Err(anyhow!("Invalid instruction: {}", input))
        }
    }
    pub fn from_shorten_line(input: &str) -> Result<Self> {
        let mut input = input.trim();
        if input.contains(" if ") {
            let (input, condition) = input.split_once(" if ").unwrap();
            let action = Self::from_action(input)?;
            Self::from_condition(condition, action)
        } else {
            Self::from_action(input)
        }
    }

    pub fn from_action(input: &str) -> Result<Self> {
        let mut input = input.trim();
        if let Some(input) = input.strip_prefix("acc + ") {
            Ok(Self::Add(input.parse()?))
        } else if let Some(input) = input.strip_suffix(" - acc") {
            Ok(Self::SubFrom(input.parse()?))
        } else {
            Err(anyhow!("Invalid instruction: {}", input))
        }
    }

    pub fn from_condition(input: &str, action: Self) -> Result<Self> {
        let mut input = input.trim();
        if let Some(input) = input.strip_prefix("acc > ") {
            Ok(Self::GreaterThen(input.parse()?, Box::new(action)))
        } else if let Some(input) = input.strip_prefix("acc < ") {
            Ok(Self::LesserThen(input.parse()?, Box::new(action)))
        } else {
            Err(anyhow!("Invalid condition: {}", input))
        }
    }

    fn execute(&self, acc: &mut i128) {
        match self {
            Self::Add(value) => *acc += value,
            Self::SubFrom(value) => *acc = value - *acc,
            Self::GreaterThen(threshold, action) => {
                if *acc > *threshold {
                    action.execute(acc);
                }
            }
            Self::LesserThen(threshold, action) => {
                if *acc < *threshold {
                    action.execute(acc);
                }
            }
        }
    }

    fn reverse_execute(&self, acc: i128) -> Vec<i128> {
        match self {
            Self::Add(value) => vec![acc - value],
            Self::SubFrom(value) => vec![value - acc],
            Self::LesserThen(threshold, action) => {
                let mut variants = vec![];
                if acc >= *threshold {
                    variants.push(acc)
                }
                for reversed in action.reverse_execute(acc) {
                    if reversed < *threshold {
                        variants.push(reversed);
                    }
                }
                variants
            }
            Self::GreaterThen(theshold, action) => {
                let mut variants = vec![];
                if acc <= *theshold {
                    variants.push(acc)
                }
                for reversed in action.reverse_execute(acc) {
                    if reversed > *theshold {
                        variants.push(reversed);
                    }
                }
                variants
            }
            _ => vec![],
        }
    }

    fn increase_theshold(&mut self, amount: i128) {
        match self {
            Self::Add(value) => *value += amount,
            Self::SubFrom(value) => *value -= amount,
            Self::GreaterThen(threshold, action) => {
                *threshold -= amount;
                action.increase_theshold(amount);
            }
            Self::LesserThen(threshold, action) => {
                *threshold += amount;
                action.increase_theshold(amount);
            }
        }
    }

    fn apply_for_range(&self, range: std::ops::RangeInclusive<i128>) -> Vec<RangeInclusive<i128>> {
        match self {
            Self::Add(value) => {
                vec![
                    if *range.start() == i128::MIN {
                        i128::MIN
                    } else {
                        range.start().saturating_add(*value)
                    }..=if *range.end() == i128::MAX {
                        i128::MAX
                    } else {
                        range.end().saturating_add(*value)
                    },
                ]
            }
            Self::SubFrom(value) => {
                vec![
                    if *range.end() == i128::MAX {
                        i128::MIN
                    } else {
                        value.saturating_sub(*range.end())
                    }..=if *range.start() == i128::MIN {
                        i128::MAX
                    } else {
                        value.saturating_sub(*range.start())
                    },
                ]
            }
            Self::GreaterThen(threshold, action) => {
                if range.contains(&(*threshold + 1)) {
                    let left_range = *range.start()..=*threshold;
                    let right_range = (*threshold + 1)..=*range.end();
                    vec![left_range]
                        .into_iter()
                        .chain(action.apply_for_range(right_range))
                        .filter(|r| r.start() <= r.end())
                        .collect()
                } else {
                    if *threshold < *range.start() {
                        action.apply_for_range(range)
                    } else {
                        vec![range]
                    }
                }
            }
            Self::LesserThen(threshold, action) => {
                if range.contains(&(*threshold - 1)) {
                    let left_range = *range.start()..=(*threshold - 1);
                    let right_range = *threshold..=*range.end();
                    vec![right_range]
                        .into_iter()
                        .chain(action.apply_for_range(left_range))
                        .filter(|r| r.start() <= r.end())
                        .collect()
                } else {
                    if *threshold > *range.end() {
                        action.apply_for_range(range)
                    } else {
                        vec![range]
                    }
                }
            }
        }
    }
}

fn merge_instructions(a: Instruction, b: Instruction) -> Option<Instruction> {
    match (a, b) {
        (Instruction::Add(a), Instruction::Add(b)) => Some(Instruction::Add(a + b)),
        (Instruction::Add(a), Instruction::SubFrom(b)) => Some(Instruction::SubFrom(b - a)),
        (Instruction::SubFrom(a), Instruction::Add(b)) => Some(Instruction::SubFrom(a + b)),
        (Instruction::SubFrom(a), Instruction::SubFrom(b)) => Some(Instruction::Add(b - a)),
        _ => None,
    }
}

const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"; // TODO: Add the test input

const TEST_1: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
"; // TODO: Add the test input

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<i128> {
        // TODO: Solve Part 1 of the puzzle
        let instructions = reader
            .lines()
            .map(|line| Instruction::from_line(&line.unwrap()))
            .collect::<Result<Vec<_>>>()?;
        let mut acc = 2026;
        for instruction in instructions {
            instruction.execute(&mut acc);
        }
        Ok(acc)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(3545, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let raw_instructions = reader
            .lines()
            .map(|line| Instruction::from_line(&line.unwrap()))
            .collect::<Result<Vec<_>>>()?;

        let mut instructions = Vec::new();

        for raw_instruction in raw_instructions {
            if instructions.is_empty() {
                instructions.push(raw_instruction);
            } else if let Some(merged_instruction) = merge_instructions(
                instructions.last().unwrap().clone(),
                raw_instruction.clone(),
            ) {
                instructions.pop();
                instructions.push(merged_instruction);
            } else {
                instructions.push(raw_instruction);
            }
        }

        let mut ranges = vec![(i128::MIN..=i128::MAX, 1)];
        for instruction in instructions {
            let mut new_ranges = vec![];
            for (range, count) in ranges.iter() {
                let applied_ranges = instruction.apply_for_range(range.clone());
                for applied_range in applied_ranges {
                    if applied_range.start() <= applied_range.end() {
                        new_ranges.push((applied_range, *count));
                    } else {
                        panic!(
                            "Warning: Ignoring empty range {:?} from instruction {:?} original range {:?}",
                            applied_range, instruction, range
                        );
                    }
                }
            }
            new_ranges
                .sort_by(|(a, _), (b, _)| a.start().cmp(b.start()).then(a.end().cmp(b.end())));
            //        println!("New ranges before merging: {:?}", new_ranges);
            ranges = vec![];
            for (range, count) in new_ranges {
                if let Some((last_range, last_count)) = ranges.pop() {
                    for (merged_range, merged_count) in
                        split_overlapping_ranges(last_range, last_count, range, count)
                    {
                        ranges.push((merged_range, merged_count));
                    }
                } else {
                    ranges.push((range, count));
                }
            }
            ranges = ranges
                .into_iter()
                .filter(|(range, _)| !range.is_empty())
                .collect();
            //       println!("Ranges after applying instruction: {:?}", ranges);
        }

        ranges
            .iter()
            .filter(|(range, _)| range.contains(&2026))
            .map(|(_, count)| *count)
            .collect::<Vec<_>>()
            .get(0)
            .map(|count| *count)
            .ok_or_else(|| anyhow!("No range contains the final value of 2026"))
    }

    assert_eq!(40, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    println!(
        "Part 2: Counting all possible starting values that lead to the final value of 2026..."
    );
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_execute_add() {
        let action = Instruction::Add(5);
        assert_eq!(action.reverse_execute(10), vec![5]);
    }

    #[test]
    fn test_reverse_sub_from() {
        let action = Instruction::SubFrom(10);
        assert_eq!(action.reverse_execute(3), vec![7]);
    }

    #[test]
    fn test_reverse_execute_greater_then_add_v1_apply() {
        let action = Instruction::GreaterThen(5, Box::new(Instruction::Add(3)));
        assert_eq!(action.reverse_execute(10), vec![7]);
    }

    #[test]
    fn reverse_execute_greater_then_add_v1_not_apply() {
        let action = Instruction::GreaterThen(5, Box::new(Instruction::Add(3)));
        assert_eq!(action.reverse_execute(4), vec![4]);
    }

    fn reverse_execute_lesser_then_add_v2_apply() {
        let action = Instruction::LesserThen(5, Box::new(Instruction::Add(-3)));
        assert_eq!(action.reverse_execute(4), vec![4, 7]);
    }

    #[test]
    fn test_greater_then_sub_from_range() {
        let a = 1031..=1078;
        let instruction = Instruction::from_line("acc = 2109 - acc if acc > 1055").unwrap();
        let result = instruction.apply_for_range(a);
        println!("Result: {:?}", result);
        assert_eq!(result, vec![1031..=1055, 1031..=1053]);
    }

    #[test]
    fn test_greater_then_sub_from_range_v2() {
        let instruction = Instruction::from_line("acc = 4773 - acc if acc > 2385").unwrap();
        let a = 2377..=2378;
        assert_eq!(instruction.apply_for_range(a), vec![2377..=2378]);
        let b = 2379..=2382;
        assert_eq!(instruction.apply_for_range(b), vec![2379..=2382]);
        let c = 2383..=2390;
        assert_eq!(
            instruction.apply_for_range(c),
            vec![2383..=2385, 2383..=2387]
        );
        let d = 2391..=2393;
        assert_eq!(instruction.apply_for_range(d), vec![2380..=2382]);
        let e = 2394..=i128::MAX;
        assert_eq!(instruction.apply_for_range(e), vec![i128::MIN..=2379]);
    }

    #[test]
    fn test_lesser_then_sub_from_range() {
        let instruction = Instruction::from_line("acc = 4765 - acc if acc < 2382").unwrap();
        let a = 2382..=2383;
        assert_eq!(instruction.apply_for_range(a), vec![2382..=2383]);
    }

    #[test]
    fn test_lesser_then_add_range() {
        let instructions = Instruction::from_line("acc = acc + -1 if acc < 2384").unwrap();
        let a = 2382..=2383;
        assert_eq!(instructions.apply_for_range(a), vec![2381..=2382]);
    }
}
