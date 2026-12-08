use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

use z3::{
    ast::{Int, Real},
    Solver,
};

const DAY: &str = "07"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Position {
    At(i64, i64),
    From(String, i64, i64),
    Between(String, String),
}

impl Position {
    fn position_type(&self) -> &str {
        match self {
            Position::At(_, _) => "At",
            Position::From(_, _, _) => "From",
            Position::Between(_, _) => "Between",
        }
    }

    fn is_about(&self, name: &str) -> bool {
        match self {
            Position::At(_, _) => false,
            Position::From(base_name, _, _) => base_name == name,
            Position::Between(name1, name2) => name1 == name || name2 == name,
        }
    }

    fn compute_position(
        &self,
        positions: &std::collections::HashMap<String, Vec<Position>>,
    ) -> Result<(i64, i64)> {
        match self {
            Position::At(x, y) => Ok((*x, *y)),
            Position::From(name, dx, dy) => {
                if let Some(&Position::At(base_x, base_y)) =
                    positions.get(name).unwrap_or(&vec![]).first()
                {
                    Ok((base_x + dx, base_y + dy))
                } else {
                    if positions.contains_key(name) {
                        Err(anyhow!("Position '{}' is not an 'At' position", name))
                    } else {
                        Err(anyhow!("Position '{}' not found", name))
                    }
                }
            }
            Position::Between(p1, p2) => {
                if let (Some(&Position::At(x1, y1)), Some(&Position::At(x2, y2))) = (
                    positions.get(p1).unwrap_or(&vec![]).first(),
                    positions.get(p2).unwrap_or(&vec![]).first(),
                ) {
                    Ok(((x1 + x2) / 2, (y1 + y2) / 2))
                } else {
                    Err(anyhow!(
                        "One or both positions '{}' and '{}' are not 'At' positions",
                        p1,
                        p2
                    ))
                }
            }
        }
    }

    fn compute_v2(
        &self,
        name: String,
        coords: &HashMap<String, (i64, i64)>,
    ) -> Result<(String, (i64, i64))> {
        match self {
            Position::At(x, y) => Ok((name, (*x, *y))),
            Position::From(base_name, dx, dy) => {
                if let Some(&(base_x, base_y)) = coords.get(base_name) {
                    Ok((name, (base_x + dx, base_y + dy)))
                } else if let Some(original_pos) = coords.get(&name) {
                    Ok((
                        base_name.clone(),
                        (original_pos.0 - dx, original_pos.1 - dy),
                    ))
                } else {
                    Err(anyhow!(
                        "Base position '{}' for '{}' not found in coordinates",
                        base_name,
                        name
                    ))
                }
            }
            Position::Between(name1, name2) => {
                if let (Some(&(x1, y1)), Some(&(x2, y2))) = (coords.get(name1), coords.get(name2)) {
                    Ok((name, ((x1 + x2) / 2, (y1 + y2) / 2)))
                } else if let (Some(&(x, y)), Some(&(x2, y2))) =
                    (coords.get(&name), coords.get(name2))
                {
                    let dx = x - x2;
                    let dy = y - y2;
                    let x1 = x2 + dx * 2;
                    let y1 = y2 + dy * 2;
                    Ok((name1.clone(), (x1, y1)))
                } else if let (Some(&(x, y)), Some(&(x1, y1))) =
                    (coords.get(&name), coords.get(name1))
                {
                    let dx: i64 = x - x1;
                    let dy: i64 = y - y1;
                    let x2 = x1 + dx * 2;
                    let y2 = y1 + dy * 2;
                    Ok((name2.clone(), (x2, y2)))
                } else {
                    Err(anyhow!(
                            "One or both base positions '{}' and '{}' for '{}' not found in coordinates",
                            name1,
                            name2,
                            name
                        ))
                }
            }
            _ => Err(anyhow!("Can not compute {}", name)),
        }
    }
}

impl FromStr for Position {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self, Self::Err> {
        if s.starts_with("at ") {
            let coords: Vec<&str> = s[3..].split(',').collect();
            if coords.len() != 2 {
                return Err(anyhow!("Invalid At position format: {}", s));
            }
            let x = coords[0].trim().parse::<i64>()?;
            let y = coords[1].trim().parse::<i64>()?;
            Ok(Position::At(x, y))
        } else if s.contains(" from ") {
            let parts: Vec<&str> = s.split(" from ").collect();
            if parts.len() != 2 {
                return Err(anyhow!("Invalid From position format: {}", s));
            }
            let coords: Vec<&str> = parts[0].split(',').collect();
            if coords.len() != 2 {
                return Err(anyhow!("Invalid From position format: {}", s));
            }
            let x = coords[0].trim().parse::<i64>()?;
            let y = coords[1].trim().parse::<i64>()?;
            Ok(Position::From(parts[1].trim().to_string(), x, y))
        } else if s.contains("between ") && s.contains(" and ") {
            let rest = s
                .strip_prefix("between ")
                .ok_or_else(|| anyhow!("Invalid Between position format: {}", s))?;
            let mut names: Vec<&str> = rest.split(" and ").map(|x| x.trim()).collect();
            names.sort();
            if names.len() != 2 {
                return Err(anyhow!("Invalid Between position format: \"{}\"", s));
            }
            Ok(Position::Between(
                names[0].trim().to_string(),
                names[1].trim().to_string(),
            ))
        } else {
            Err(anyhow!("Unknown position format: {}", s))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Rule {
    At(String, i64, i64),
    From(String, i64, i64, String),
    Between(String, String, String),
}

impl Rule {
    fn from(name: String, position: Position) -> Self {
        match position {
            Position::At(x, y) => Rule::At(name, x, y),
            Position::From(base_name, dx, dy) => Rule::From(name, dx, dy, base_name),
            Position::Between(name1, name2) => Rule::Between(name, name1, name2),
        }
    }

    fn replace_name(&mut self, old_name: &str, new_name: &str) {
        match self {
            Rule::At(name, _, _) => {
                if name == old_name {
                    *name = new_name.to_string();
                }
            }
            Rule::From(name, _, _, base_name) => {
                if name == old_name {
                    *name = new_name.to_string();
                }
                if base_name == old_name {
                    *base_name = new_name.to_string();
                }
            }
            Rule::Between(middle, left, right) => {
                if middle == old_name {
                    *middle = new_name.to_string();
                }
                if left == old_name {
                    *left = new_name.to_string();
                }
                if right == old_name {
                    *right = new_name.to_string();
                }
            }
        }
    }

    fn get_same_point_name(&self, rule: &Rule) -> Option<(String, String)> {
        match (self, rule) {
            (Rule::At(name1, x1, y1), Rule::At(name2, x2, y2)) if x1 == x2 && y1 == y2 => {
                Some((name1.clone(), name2.clone()))
            }
            (Rule::From(name1, dx1, dy1, base1), Rule::From(name2, dx2, dy2, base2))
                if name1 == name2 && dx1 == dx2 && dy1 == dy2 =>
            {
                Some((base1.clone(), base2.clone()))
            }
            (Rule::From(name1, dx1, dy1, base1), Rule::From(name2, dx2, dy2, base2))
                if base1 == base2 && dx1 == dx2 && dy1 == dy2 =>
            {
                Some((name1.clone(), name2.clone()))
            }
            (Rule::Between(middle1, left1, right1), Rule::Between(middle2, left2, right2))
                if left1 == left2 && right1 == right2 =>
            {
                Some((middle1.clone(), middle2.clone()))
            }
            (Rule::Between(middle1, left1, right1), Rule::Between(middle2, left2, right2))
                if middle1 == middle2 && right1 == right2 =>
            {
                Some((left1.clone(), left2.clone()))
            }
            (Rule::Between(middle1, left1, right1), Rule::Between(middle2, left2, right2))
                if middle1 == middle2 && left1 == left2 =>
            {
                Some((right1.clone(), right2.clone()))
            }
            _ => None,
        }
    }

    fn is_about(&self, name: &str) -> bool {
        match self {
            Rule::At(n, _, _) => n == name,
            Rule::From(n, _, _, base) => n == name || base == name,
            Rule::Between(middle, left, right) => middle == name || left == name || right == name,
        }
    }

    fn compute(&self, coords: &HashMap<String, (i64, i64)>) -> Result<(String, (i64, i64))> {
        match self {
            Rule::At(name, x, y) => Ok((name.clone(), (*x, *y))),
            Rule::From(name, dx, dy, base_name) => {
                let position = Position::From(base_name.clone(), *dx, *dy);
                position.compute_v2(name.clone(), coords)
            }
            Rule::Between(middle, left, right) => {
                let position = Position::Between(left.clone(), right.clone());
                position.compute_v2(middle.clone(), coords)
            }
            _ => Err(anyhow!("Cannot compute coordinates for rule {:?}", self)),
        }
    }

    fn names(&self) -> Vec<String> {
        match self {
            Rule::At(name, _, _) => vec![name.clone()],
            Rule::From(name, _, _, base_name) => vec![name.clone(), base_name.clone()],
            Rule::Between(middle, left, right) => vec![middle.clone(), left.clone(), right.clone()],
        }
    }
}

fn line_rule(r1: &Rule, r2: &Rule) -> Option<(String, String, String, String)> {
    match (r1, r2) {
        (Rule::Between(m1, l1, r1), Rule::Between(m2, l2, r2)) => {
            if m1 == l2 && r1 == m2 {
                return Some((l1.clone(), m1.clone(), r1.clone(), r2.clone()));
            }
            if m1 == r2 && r1 == m2 {
                return Some((l1.clone(), m1.clone(), r1.clone(), l2.clone()));
            }
            if m1 == l2 && l1 == m2 {
                return Some((r1.clone(), m1.clone(), l1.clone(), r2.clone()));
            }
            if l1 == m2 && m1 == r2 {
                return Some((r1.clone(), m1.clone(), l1.clone(), l2.clone()));
            }
            None
        }
        _ => None,
    }
}

fn read_position(s: String) -> Result<(String, Position)> {
    let parts = s.split(" is ").collect::<Vec<&str>>();
    let position = Position::from_str(parts[1].trim())?;
    Ok((parts[0].trim().to_string(), position))
}

fn read_rule(s: String) -> Result<Rule> {
    let (name, position) = read_position(s)?;
    Ok(Rule::from(name, position))
}

fn get_rules_about(names: &Vec<String>, rules: &[Rule]) -> Vec<Rule> {
    let mut result = Vec::new();
    for name in names {
        for rule in rules.iter().filter(|r| r.is_about(name)) {
            result.push(rule.clone());
        }
    }
    result
        .into_iter()
        .collect::<HashSet<Rule>>()
        .into_iter()
        .collect()
}

fn print_rules(p_name: String, rules: &Vec<Rule>) -> () {
    println!("Rules about {}:", p_name);
    for rule in rules.iter().filter(|r| r.is_about(&p_name)) {
        println!("  {:?}", rule);
    }
}

const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"; // TODO: Add the test input

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part<R: BufRead>(reader: R, point_name: String) -> Result<String> {
        // TODO: Solve Part 1 of the puzzle
        let mut positions = reader
            .lines()
            .flatten()
            .map(read_position)
            .collect::<Result<Vec<(String, Position)>>>()?;
        let mut known_positions = HashMap::<String, (i64, i64)>::new();

        let mut repeated_positions = HashMap::<Position, Vec<String>>::new();
        let mut same_points = HashMap::<String, Vec<String>>::from([
            ("FPV".to_string(), vec!["KFKRK".to_string()]),
            ("KFKRK".to_string(), vec!["FPV".to_string()]),
        ]);
        for position in positions.iter() {
            repeated_positions
                .entry(position.1.clone())
                .or_insert_with(Vec::new)
                .push(position.0.clone());
        }
        for (pos, names) in repeated_positions.iter() {
            if names.len() > 1 {
                for name in names.iter() {
                    for other_name in names.iter() {
                        if name != other_name {
                            same_points
                                .entry(name.clone())
                                .or_insert_with(Vec::new)
                                .push(other_name.clone());
                        }
                    }
                }
            }
        }

        let mut updated = true;
        let mut count = 0;
        while known_positions.get(&point_name).is_none() && (updated || count < 20) {
            count += 1;
            updated = false;
            let mut next_positions = Vec::<(String, Position)>::new();
            for position in positions {
                let (name, pos) = position;
                match pos.compute_v2(name.clone(), &known_positions) {
                    Result::Ok((resolved_name, (x, y))) => {
                        if known_positions
                            .insert(resolved_name.clone(), (x, y))
                            .is_none()
                        {
                            updated = true;
                            let mut que = VecDeque::new();
                            que.push_back(resolved_name.clone());
                            let mut visited = HashSet::new();
                            while let Some(current) = que.pop_front() {
                                if visited.contains(&current) {
                                    continue;
                                }
                                visited.insert(current.clone());
                                known_positions.insert(current.clone(), (x, y));
                                if let Some(same_names) = same_points.get(&current) {
                                    for same_name in same_names {
                                        que.push_back(same_name.clone());
                                    }
                                }
                            }
                        }
                    }
                    Err(_) => {
                        next_positions.push((name, pos));
                    }
                }
            }

            positions = next_positions;
        }

        match known_positions.get(&point_name) {
            Some(&(x, y)) => Ok(format!("{},{}", x, y)),
            None => Err(anyhow!("Could not resolve position for {}", point_name)),
        }
    }

    fn part2<R: BufRead>(reader: R, point_name: String) -> Result<String> {
        let rules = reader
            .lines()
            .flatten()
            .map(read_rule)
            .collect::<Result<Vec<Rule>>>()?;

        let mut consts = HashMap::<String, (Real, Real)>::new();
        let solver = Solver::new();

        let variables = rules
            .iter()
            .flat_map(|rule| rule.names())
            .collect::<HashSet<String>>();
        println!("Variables count: {}", variables.len());
        println!("Rules count: {}", rules.len());
        for variable in variables {
            let x_name = format!("{}_x", variable);
            let y_name = format!("{}_y", variable);
            let x_const = Real::fresh_const(x_name.as_str());
            let y_const = Real::fresh_const(y_name.as_str());
            consts.insert(variable.clone(), (x_const, y_const));
        }

        for rule in rules.iter() {
            match rule {
                Rule::At(name, x, y) => {
                    if let Some((x_const, y_const)) = consts.get(name) {
                        solver.assert(x_const.eq(Real::from_rational(*x, 1)));
                        solver.assert(y_const.eq(Real::from_rational(*y, 1)));
                    } else {
                        return Err(anyhow!("Constant for '{}' not found", name));
                    }
                }
                Rule::From(name, dx, dy, base_name) => {
                    if let (Some((x_const, y_const)), Some((base_x_const, base_y_const))) =
                        (consts.get(name), consts.get(base_name))
                    {
                        solver.assert((x_const - base_x_const).eq(Real::from_rational(*dx, 1)));
                        solver.assert((y_const - base_y_const).eq(Real::from_rational(*dy, 1)));
                    } else {
                        return Err(anyhow!(
                            "Constant for '{}' or base '{}' not found",
                            name,
                            base_name
                        ));
                    }
                }
                Rule::Between(middle, left, right) => {
                    if let (
                        Some((middle_x, middle_y)),
                        Some((left_x, left_y)),
                        Some((right_x, right_y)),
                    ) = (consts.get(middle), consts.get(left), consts.get(right))
                    {
                        solver.assert(
                            (Real::from_rational(2i64, 1) * middle_x - left_x - right_x)
                                .eq(Real::from_rational(0, 1)),
                        );

                        solver.assert(
                            (Real::from_rational(2i64, 1) * middle_y - left_y - right_y)
                                .eq(Real::from_rational(0, 1)),
                        );
                    } else {
                        return Err(anyhow!(
                            "Constant for '{}' or '{}' or '{}' not found",
                            middle,
                            left,
                            right
                        ));
                    }
                }
            }
        }

        assert_eq!(solver.check(), z3::SatResult::Sat);

        let goal = consts
            .get(&point_name)
            .ok_or_else(|| anyhow!("Constant for '{}' not found", point_name))?
            .clone();

        println!("Solving for position of '{}'", point_name);
        let model = solver
            .get_model()
            .ok_or_else(|| anyhow!("No model found"))?;
        let x = model
            .eval(&goal.0, true)
            .ok_or_else(|| anyhow!("Could not evaluate x"))?;

        let y = model
            .eval(&goal.1, true)
            .ok_or_else(|| anyhow!("Could not evaluate y"))?;

        let result = format!("{:.0},{:.0}", x, y);
        println!("Computed position for '{}': {}", point_name, result);

        Ok(result) // TODO: Return the computed position as a string
    }

    // TODO: Set the expected answer for the test input
    /*
    assert_eq!(
        "10185,13797",
        part2(BufReader::new(TEST.as_bytes()), "SHOVEL".to_string())?
    );
    */

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file, "SHOVEL".to_string())?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file, "X".to_string())?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_type_at() {
        assert_eq!(Position::At(1, 2).position_type(), "At");
    }

    #[test]
    fn test_position_type_from() {
        assert_eq!(
            Position::From("name".to_string(), 1, 2).position_type(),
            "From"
        );
    }

    #[test]
    fn test_position_type_between() {
        assert_eq!(
            Position::Between("name1".to_string(), "name2".to_string()).position_type(),
            "Between"
        );
    }

    #[test]
    fn test_from_str_at() {
        let pos = Position::from_str("at 10606,13707");
        assert!(pos.is_ok());
        let pos = pos.unwrap();
        assert_eq!(pos, Position::At(10606, 13707));
    }

    #[test]
    fn test_from_str_from() {
        let pos = Position::from_str("+17, -161 from A");
        assert!(pos.is_ok());
        let pos = pos.unwrap();
        assert_eq!(pos, Position::From("A".to_string(), 17, -161));
    }

    #[test]
    fn test_from_str_between() {
        let pos = Position::from_str("between A and B");
        assert!(pos.is_ok(), "Failed to parse position: {:?}", pos);
        let pos = pos.unwrap();
        assert_eq!(pos, Position::Between("A".to_string(), "B".to_string()));
    }

    #[test]
    fn compute_position_at() {
        let mut positions = std::collections::HashMap::new();
        positions.insert("A".to_string(), vec![Position::At(10, 20)]);
        let pos = Position::At(5, 15);
        let result = pos.compute_position(&positions);
        assert!(result.is_ok());
        let (x, y) = result.unwrap();
        assert_eq!((x, y), (5, 15));
    }

    #[test]
    fn compute_position_from() {
        let mut positions = std::collections::HashMap::new();
        positions.insert("A".to_string(), vec![Position::At(10, 20)]);
        let pos = Position::From("A".to_string(), 5, -5);
        let result = pos.compute_position(&positions);
        assert!(result.is_ok());
        let (x, y) = result.unwrap();
        assert_eq!((x, y), (15, 15));
    }

    #[test]
    fn compute_position_from_invalid() {
        let mut positions = std::collections::HashMap::new();
        positions.insert(
            "A".to_string(),
            vec![Position::From("B".to_string(), 5, -5)],
        );
        let pos = Position::From("A".to_string(), 5, -5);
        let result = pos.compute_position(&positions);
        assert!(result.is_err());
    }

    #[test]
    fn compute_position_between() {
        let mut positions = std::collections::HashMap::new();
        positions.insert("A".to_string(), vec![Position::At(10, 20)]);
        positions.insert("B".to_string(), vec![Position::At(30, 40)]);
        let pos = Position::Between("A".to_string(), "B".to_string());
        let result = pos.compute_position(&positions);
        assert!(result.is_ok());
        let (x, y) = result.unwrap();
        assert_eq!((x, y), (20, 30));
    }

    #[test]
    fn compute_position_between_invalid() {
        let mut positions = std::collections::HashMap::new();
        positions.insert(
            "A".to_string(),
            vec![Position::From("B".to_string(), 5, -5)],
        );
        let pos = Position::Between("A".to_string(), "B".to_string());
        let result = pos.compute_position(&positions);
        assert!(result.is_err());
    }

    #[test]
    fn test_compute_v2_at() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("A".to_string(), (10, 20));
        let pos = Position::At(5, 15);
        let result = pos.compute_v2("A".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "A");
        assert_eq!((x, y), (5, 15));
    }

    #[test]
    fn test_compute_v2_from_normal() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("A".to_string(), (10, 20));
        let pos = Position::From("A".to_string(), 5, -5);
        let result = pos.compute_v2("B".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "B");
        assert_eq!((x, y), (15, 15));
    }

    #[test]
    fn test_compute_v2_from_reverse() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("A".to_string(), (15, 15));
        let pos = Position::From("B".to_string(), 5, -5);
        let result = pos.compute_v2("A".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "B");
        assert_eq!((x, y), (10, 20));
    }

    #[test]
    fn test_compute_v2_between_normal() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("A".to_string(), (10, 20));
        coords.insert("B".to_string(), (30, 40));
        let pos = Position::Between("A".to_string(), "B".to_string());
        let result = pos.compute_v2("C".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "C");
        assert_eq!((x, y), (20, 30));
    }

    #[test]
    fn test_compute_v2_between_first_missing() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("B".to_string(), (30, 40));
        coords.insert("C".to_string(), (20, 30));
        let pos = Position::Between("A".to_string(), "B".to_string());
        let result = pos.compute_v2("C".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "A");
        assert_eq!((x, y), (10, 20));
    }

    #[test]
    fn test_compute_v2_between_second_missing() {
        let mut coords = std::collections::HashMap::new();
        coords.insert("A".to_string(), (10, 20));
        coords.insert("C".to_string(), (20, 30));
        let pos = Position::Between("A".to_string(), "B".to_string());
        let result = pos.compute_v2("C".to_string(), &coords);
        assert!(result.is_ok());
        let (name, (x, y)) = result.unwrap();
        assert_eq!(name, "B");
        assert_eq!((x, y), (30, 40));
    }

    #[test]
    fn test_line_rule() {
        let rule1 = Rule::Between("B".to_string(), "A".to_string(), "C".to_string());
        let rule2 = Rule::Between("C".to_string(), "B".to_string(), "D".to_string());
        let result = line_rule(&rule1, &rule2);
        assert!(result.is_some());
        let (name1, name2, name3, name4) = result.unwrap();
        assert_eq!(name1, "A");
        assert_eq!(name2, "B");
        assert_eq!(name3, "C");
        assert_eq!(name4, "D");
    }

    #[test]
    fn test_line_rule_v2() {
        let rule1 = Rule::Between("B".to_string(), "A".to_string(), "C".to_string());
        let rule2 = Rule::Between("C".to_string(), "D".to_string(), "B".to_string());
        let result = line_rule(&rule1, &rule2);
        assert!(result.is_some(), "Expected Some, got None");
        let (name1, name2, name3, name4) = result.unwrap();
        assert_eq!(name1, "A");
        assert_eq!(name2, "B");
        assert_eq!(name3, "C");
        assert_eq!(name4, "D");
    }

    #[test]
    fn test_line_rule_v3() {
        let rule1 = Rule::Between("B".to_string(), "C".to_string(), "A".to_string());
        let rule2 = Rule::Between("C".to_string(), "B".to_string(), "D".to_string());
        let result = line_rule(&rule1, &rule2);
        assert!(result.is_some());
        let (name1, name2, name3, name4) = result.unwrap();
        assert_eq!(name1, "A");
        assert_eq!(name2, "B");
        assert_eq!(name3, "C");
        assert_eq!(name4, "D");
    }

    #[test]
    fn test_line_rule_v4() {
        let rule1 = Rule::Between("B".to_string(), "C".to_string(), "A".to_string());
        let rule2 = Rule::Between("C".to_string(), "D".to_string(), "B".to_string());
        let result = line_rule(&rule1, &rule2);
        assert!(result.is_some());
        let (name1, name2, name3, name4) = result.unwrap();
        assert_eq!(name1, "A");
        assert_eq!(name2, "B");
        assert_eq!(name3, "C");
        assert_eq!(name4, "D");
    }
}
