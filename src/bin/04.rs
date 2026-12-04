use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"; // TODO: Add the test input

const TEST_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

const AVAILABLE_COLORS: &str = "roygbv";

fn is_matched_pattern(n: usize, s: String) -> bool {
    let mut pattern = (0..n).map(|_| '?').collect::<Vec<char>>();
    for (i, c) in s.chars().enumerate() {
        if c == '?' {
            continue;
        }
        if pattern[i % n] == '?' {
            pattern[i % n] = c;
        } else if pattern[i % n] != c {
            return false;
        }
    }
    true
}

fn min_cost(s: String) -> usize {
    for i in 1..=s.len() {
        if is_matched_pattern(i, s.clone()) {
            return i;
        }
    }
    s.len()
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let answer = reader.lines().flatten().map(min_cost).sum();
        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(16, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let bigline = reader.lines().flatten().collect::<String>();
        Ok(min_cost(bigline))
    }

    assert_eq!(16, part2(BufReader::new(TEST_2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
