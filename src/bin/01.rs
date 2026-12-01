use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "01"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("../input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"; // TODO: Add the test input

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn read_input<R: BufRead>(reader: R) -> Result<Vec<(usize, usize)>> {
        let numbers = reader
            .lines()
            .flatten()
            .map(|x| x.parse::<usize>().unwrap());
        let mut counter = HashMap::<usize, usize>::new();
        for num in numbers {
            let mut_counter = counter.entry(num).or_insert(0);
            *mut_counter += 1;
        }
        let res = counter.into_iter().collect::<Vec<(usize, usize)>>();
        Ok(res)
    }

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let mut res = read_input(reader)?;
        res.sort_by_key(|x| Reverse(x.1));
        let mul = res.iter().take(3).map(|x| x.0).product::<usize>();
        Ok(mul)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut res = read_input(reader)?;
        res.sort_by_key(|x| x.1);
        let mul = res.iter().take(3).map(|x| x.0).product::<usize>();
        Ok(mul)
    }

    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
