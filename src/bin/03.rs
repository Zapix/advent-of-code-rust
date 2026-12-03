use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const PART_1_TEST_1: &str = "\
#...#
.....
.....
.....
#...#
";
const PART_1_ANSWER_1: usize = 1; // TODO: Add the expected answer for the test input

const PART_1_TEST_2: &str = "\
.#..#
.....
.....
.#..#
.....
"; // TODO: Add the test input
const PART_1_ANSWER_2: usize = 1; // TODO: Add the expected answer for the test input

const PART_1_TEST_3: &str = "\
.#..#
.....
.....
.#..#
.....
"; // TODO: Add the test input
const PART_1_ANSWER_3: usize = 1; // TODO: Add the expected answer for the test input

const PART_1_TEST_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
"; // TODO: Add the test input
const PART_1_ANSWER_4: usize = 1; // TODO: Add the expected answer for the test input

const PART_1_TEST_5: &str = "\
#..#
.##.
.##.
#..#
"; // TODO: Add the test input
const PART_1_ANSWER_5: usize = 2; // TODO: Add the expected answer for the test input

const PART_1_TEST_6: &str = "\
#...#
.....
..#.#
.....
#.#.#
"; // TODO: Add the test input
const PART_1_ANSWER_6: usize = 2;

const PART_1_TEST_7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"; // TODO: Add the test input
const PART_1_ANSWER_7: usize = 2;

const PART_1_TEST_8: &str = "\
.##..
.##.#
.....
#.##.
..##.
"; // TODO: Add the test input
const PART_1_ANSWER_8: usize = 2;

const PART_1_TEST_9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
"; // TODO: Add the test input
const PART_1_ANSWER_9: usize = 5;

const PART_1_TEST_10: &str = "\
#####
#####
#####
#####
#####
"; // TODO: Add the test input
const PART_1_ANSWER_10: usize = 30;

const PART_2_TEST_N: &str = "\
";
const PART_2_ANSWER_N: usize = 5;

const PART_2_TEST_1: &str = "\
.#...
....#
.....
#....
...#."; // TODO: Add the test input
const PART_2_ANSWER_1: usize = 1;

const PART_2_TEST_2: &str = "\
#...#
.....
.....
.....
#...#
"; // TODO: Add the test input
const PART_2_ANSWER_2: usize = 1;

const PART_2_TEST_3: &str = "\
..#..
.....
#...#
.....
..#.."; // TODO: Add the test input
const PART_2_ANSWER_3: usize = 1;

const PART_2_TEST_4: &str = "\
....#..
.......
#......
.......
......#
.......
..#...."; // TODO: Add the test input
const PART_2_ANSWER_4: usize = 1;

const PART_2_TEST_5: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"; // TODO: Add the test input
const PART_2_ANSWER_5: usize = 6;

const PART_2_TEST_6: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."; // TODO: Add the test input
const PART_2_ANSWER_6: usize = 6;

const PART_2_TEST_7: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#"; // TODO: Add the test input
const PART_2_ANSWER_7: usize = 5;

const PART_2_TEST_8: &str = "\
#######
#######
#######
#######
#######
#######
#######"; // TODO: Add the test input
const PART_2_ANSWER_8: usize = 196;

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn count_squares(forest: &Vec<Vec<char>>, i: usize, j: usize) -> usize {
        let size = if forest.len() - i < forest[i].len() - j {
            forest.len() - i
        } else {
            forest[i].len() - j
        };
        if size == 1 {
            return 0;
        }
        (1..size)
            .map(|k| {
                if forest[i][j + k] == '#' && forest[i + k][j + k] == '#' && forest[i + k][j] == '#'
                {
                    1
                } else {
                    0
                }
            })
            .sum()
    }

    fn make_square(
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        dx: i32,
        dy: i32,
        m: usize,
        n: usize,
    ) -> Result<[(usize, usize); 4]> {
        let x3 = x2 - dy;
        let y3 = y2 + dx;
        let x4 = x1 - dy;
        let y4 = y1 + dx;
        if x3 < 0 || x3 >= m as i32 || y3 < 0 || y3 >= n as i32 {
            return Err(anyhow!("Square goes out of bounds"));
        }
        if x4 < 0 || x4 >= m as i32 || y4 < 0 || y4 >= n as i32 {
            return Err(anyhow!("Square goes out of bounds"));
        }
        let mut square = [
            (x1 as usize, y1 as usize),
            (x2 as usize, y2 as usize),
            (x3 as usize, y3 as usize),
            (x4 as usize, y4 as usize),
        ];
        square.sort_by_key(|&(x, y)| (x, y));
        Ok(square)
    }

    fn possible_squares(
        x1: usize,
        y1: usize,
        x2: usize,
        y2: usize,
        m: usize,
        n: usize,
    ) -> Result<Vec<[(usize, usize); 4]>> {
        let x1: i32 = x1.try_into()?;
        let x2: i32 = x2.try_into()?;
        let y1: i32 = y1.try_into()?;
        let y2: i32 = y2.try_into()?;
        let dx = x2 - x1;
        let dy = y2 - y1;

        if dx == 0 && dy == 0 {
            return Ok(vec![]);
        }

        let result = [(dx, dy), (-dx, -dy)]
            .into_iter()
            .filter_map(|(dx, dy)| make_square(x1, y1, x2, y2, dx, dy, m, n).ok())
            .collect::<Vec<_>>();
        Ok(result)
    }

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut count = 0usize;
        let mut tree_counter = 0usize;
        let forest = reader
            .lines()
            .flatten()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        for i in 0..forest.len() {
            for j in 0..forest[i].len() {
                if forest[i][j] == '#' {
                    count += count_squares(&forest, i, j);
                    tree_counter += 1;
                }
            }
        }
        Ok(count)
    }

    // TODO: Set the expected answer for the test input
    for (test_input, expected_answer) in [
        (PART_1_TEST_1, PART_1_ANSWER_1),
        (PART_1_TEST_2, PART_1_ANSWER_2),
        (PART_1_TEST_3, PART_1_ANSWER_3),
        (PART_1_TEST_4, PART_1_ANSWER_4),
        (PART_1_TEST_5, PART_1_ANSWER_5),
        (PART_1_TEST_6, PART_1_ANSWER_6),
        (PART_1_TEST_7, PART_1_ANSWER_7),
        (PART_1_TEST_8, PART_1_ANSWER_8),
        (PART_1_TEST_9, PART_1_ANSWER_9),
        (PART_1_TEST_10, PART_1_ANSWER_10),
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

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let forest: Vec<(usize, usize)> = reader
            .lines()
            .flatten()
            .enumerate()
            .map(|(i, line)| {
                line.chars()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(j, c)| if c == '#' { Some((i, j)) } else { None })
                    .collect::<Vec<_>>()
            })
            .flatten()
            .collect::<Vec<_>>();

        let mut squares_found = HashSet::new();
        for i in 0..forest.len() {
            for j in i + 1..forest.len() {
                let (x1, y1) = forest[i];
                let (x2, y2) = forest[j];
                let squares = possible_squares(x1, y1, x2, y2, 1000, 1000)?;
                for square in squares {
                    if square.iter().all(|&(x, y)| forest.contains(&(x, y))) {
                        squares_found.insert(square);
                    }
                }
            }
        }

        Ok(squares_found.len())
    }

    for (i, (test_input, expected_answer)) in [
        (PART_2_TEST_1, PART_2_ANSWER_1),
        (PART_2_TEST_2, PART_2_ANSWER_2),
        (PART_2_TEST_3, PART_2_ANSWER_3),
        (PART_2_TEST_4, PART_2_ANSWER_4),
        (PART_2_TEST_5, PART_2_ANSWER_5),
        (PART_2_TEST_6, PART_2_ANSWER_6),
        (PART_2_TEST_7, PART_2_ANSWER_7),
        (PART_2_TEST_8, PART_2_ANSWER_8),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            expected_answer,
            part2(BufReader::new(test_input.as_bytes()))?,
            "Test {} failed",
            i + 1
        );
    }

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
