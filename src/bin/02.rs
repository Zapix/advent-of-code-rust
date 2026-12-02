use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "02"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST_1: &str = "obbvb"; // TODO: Add the test input
const ANSWER_1: usize = 16; // TODO: Add the expected answer for the test input

const TEST_2: &str = "roygbv";
const ANSWER_2: usize = 11; // TODO: Add the expected answer for the test input

const TEST_3: &str = "vbgyor";
const ANSWER_3: usize = 30;

const TEST_4: &str = "vvvvvv";
const ANSWER_4: usize = 35;

const HASHMAP: &[(char, usize)] = &[('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];

const P2_TEST_1: &str = "rrbbyy";
const P2_ANSWER_1: usize = 32; // TODO: Add the expected answer for the test input

const P2_TEST_2: &str = "vrvbvg";
const P2_ANSWER_2: usize = 33; // TODO: Add the expected answer for the test input

const P2_TEST_3: &str = "groovyyoyo";
const P2_ANSWER_3: usize = 55;

const P2_TEST_4: &str = "roygbvroygbvroygbv";
const P2_ANSWER_4: usize = 103;

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let color_map: HashMap<char, usize> = HASHMAP.iter().cloned().collect();
        let color_length = color_map.len();
        // TODO: Solve Part 1 of the puzzle
        let mut current_position = 0usize;

        let line = reader
            .lines()
            .flatten()
            .next()
            .ok_or_else(|| anyhow!("No input line found"))?;
        for c in line.chars() {
            let delta = *color_map
                .get(&c)
                .ok_or_else(|| anyhow!("Invalid color character: {}", c))?;
            current_position += if delta > (current_position % color_length) {
                delta - (current_position % color_length)
            } else {
                color_length - (current_position % color_length) + delta
            };
        }

        Ok(current_position)
    }

    // TODO: Set the expected answer for the test input
    for (test_input, expected_answer) in [
        (TEST_1, ANSWER_1),
        (TEST_2, ANSWER_2),
        (TEST_3, ANSWER_3),
        (TEST_4, ANSWER_4),
    ] {
        assert_eq!(
            expected_answer,
            part1(BufReader::new(test_input.as_bytes()))?
        );
    }

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn permute_helper(current: &mut Vec<char>, start: usize, results: &mut Vec<Vec<char>>) {
        if start == current.len() - 1 {
            results.push(current.clone());
            return;
        }
        for i in start..current.len() {
            current.swap(start, i);
            permute_helper(current, start + 1, results);
            current.swap(start, i); // backtrack
        }
    }

    fn permute_colors(colors: &[char]) -> Vec<Vec<char>> {
        let mut results = Vec::new();
        let mut current = colors.to_vec();
        permute_helper(&mut current, 0, &mut results);
        results
    }

    let permutations: Vec<HashMap<char, usize>> =
        permute_colors(&HASHMAP.iter().map(|(c, _)| *c).collect::<Vec<_>>())
            .into_iter()
            .map(|perm| {
                perm.into_iter()
                    .enumerate()
                    .map(|(i, c)| (c, i))
                    .collect::<HashMap<_, _>>()
            })
            .collect();

    fn part2<R: BufRead>(reader: R, permutations: &Vec<HashMap<char, usize>>) -> Result<usize> {
        let line = reader
            .lines()
            .flatten()
            .next()
            .ok_or_else(|| anyhow!("No input line found"))?;
        permutations
            .iter()
            .map(|color_map| {
                let mut line_chars = line.chars().collect::<Vec<_>>();
                line_chars.sort_by_key(|c| color_map.get(c).copied().unwrap_or(usize::MAX));
                part1(BufReader::new(
                    line_chars.into_iter().collect::<String>().as_bytes(),
                ))
                .unwrap_or(usize::MAX)
            })
            .max()
            .ok_or_else(|| anyhow!("No permutations found"))
    }

    for (test_input, expected_answer) in [
        (P2_TEST_1, P2_ANSWER_1),
        (P2_TEST_2, P2_ANSWER_2),
        (P2_TEST_3, P2_ANSWER_3),
        (P2_TEST_4, P2_ANSWER_4),
    ] {
        assert_eq!(
            expected_answer,
            part2(BufReader::new(test_input.as_bytes()), &permutations)?
        );
    }

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file, &permutations)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
