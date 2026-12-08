use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "08"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
"; // TODO: Add the test input

#[derive(Debug)]
struct InputData {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn read_input_data<R: BufRead>(reader: R) -> Result<InputData> {
    let mut lines = reader.lines();
    let seed_line = lines.next().ok_or_else(|| anyhow!("Missing seed line"))??;
    let password_start_line = lines
        .next()
        .ok_or_else(|| anyhow!("Missing password start line"))??;
    let password_length_line = lines
        .next()
        .ok_or_else(|| anyhow!("Missing password length line"))??;
    let seed = seed_line
        .strip_prefix("Seed: ")
        .ok_or_else(|| anyhow!("Invalid seed line format"))?
        .to_string();
    let password_start = password_start_line
        .strip_prefix("Password start: ")
        .ok_or_else(|| anyhow!("Invalid password start line format"))?
        .parse::<usize>()?;
    let password_length = password_length_line
        .strip_prefix("Password length: ")
        .ok_or_else(|| anyhow!("Invalid password length line format"))?
        .parse::<usize>()?;
    Ok(InputData {
        seed,
        password_start,
        password_length,
    })
}

fn get_original_position(x: usize, n: usize) -> usize {
    if x <= n {
        x
    } else {
        let dx = x - n;
        let mut k = 1usize;
        while k * (k + 1) / 2 < dx {
            k += 1;
        }
        let full_size = n + (k * (k + 1)) / 2;
        let dr = full_size - x;
        get_original_position(k + dr, n)
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        // TODO: Solve Part 1 of the puzzle
        let input_data = read_input_data(reader)?;
        println!("Parsed input data: {:?}", input_data);
        let password = (0..(input_data.password_length))
            .map(|i| get_original_position(input_data.password_start + i, input_data.seed.len()))
            .map(|pos| input_data.seed.chars().nth(pos - 1).unwrap())
            .collect::<String>();
        Ok(password)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!("dceacbed", part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<String> {
        let mut input_data = read_input_data(reader)?;
        input_data.password_start += 100000000000000;
        println!("Parsed input data: {:?}", input_data);
        let password = (0..(input_data.password_length))
            .map(|i| get_original_position(input_data.password_start + i, input_data.seed.len()))
            .map(|pos| input_data.seed.chars().nth(pos - 1).unwrap())
            .collect::<String>();
        Ok(password)
    }

    assert_eq!("edebcaac", part2(BufReader::new(TEST.as_bytes()))?);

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
    fn test_get_original_position() {
        assert_eq!(get_original_position(1, 5), 1);
        assert_eq!(get_original_position(5, 5), 5);
        assert_eq!(get_original_position(6, 5), 1);
        assert_eq!(get_original_position(7, 5), 3);
        assert_eq!(get_original_position(8, 5), 2);
        assert_eq!(get_original_position(9, 5), 5);
        assert_eq!(get_original_position(10, 5), 4);
        assert_eq!(get_original_position(11, 5), 3);
        assert_eq!(get_original_position(12, 5), 3);
        assert_eq!(get_original_position(13, 5), 1);
        assert_eq!(get_original_position(14, 5), 5);
        assert_eq!(get_original_position(15, 5), 4);
        assert_eq!(get_original_position(16, 5), 5);
        assert_eq!(get_original_position(17, 5), 2);
        assert_eq!(get_original_position(18, 5), 3);
        assert_eq!(get_original_position(19, 5), 1);
        assert_eq!(get_original_position(20, 5), 5);
    }
}
