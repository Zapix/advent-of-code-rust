use adv_code_2024::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "06"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn increase_connection_count(
        connection_to_nodes: &mut HashMap<usize, HashSet<usize>>,
        node: usize,
        count: usize,
    ) {
        let mut increased = false;
        for c in (1..4).rev() {
            if let Some(set) = connection_to_nodes.get_mut(&c) {
                if set.remove(&node) {
                    connection_to_nodes
                        .entry(c + count)
                        .or_default()
                        .insert(node);
                    increased = true;
                    break;
                }
            }
        }
        if !increased {
            connection_to_nodes.entry(count).or_default().insert(node);
        }
    }

    fn decrease_connection_count_by_1(
        connection_to_nodes: &mut HashMap<usize, HashSet<usize>>,
        node: usize,
    ) {
        for c in (0..=4).rev() {
            if let Some(set) = connection_to_nodes.get_mut(&c) {
                if set.contains(&node) {
                    set.remove(&node);
                    if c > 0 {
                        connection_to_nodes.entry(c - 1).or_default().insert(node);
                    }
                    break;
                }
            }
        }
    }

    fn read_graph_and_connection_counts<R: BufRead>(
        reader: R,
    ) -> Result<(
        HashMap<usize, HashSet<usize>>,
        HashMap<usize, HashSet<usize>>,
    )> {
        let mut graph = HashMap::<usize, HashSet<usize>>::new();
        let mut connection_to_nodes = HashMap::<usize, HashSet<usize>>::from([
            (0, HashSet::new()),
            (1, HashSet::new()),
            (2, HashSet::new()),
            (3, HashSet::new()),
            (4, HashSet::new()),
        ]);
        let lines = reader.lines().flatten();
        for s in lines {
            let (node, connections) = s
                .split_once('-')
                .ok_or_else(|| anyhow!("Invalid line format: {}", s))?;
            let node = node.parse::<usize>()?;
            let connections = connections
                .split(',')
                .map(|c| {
                    c.parse::<usize>()
                        .map_err(|e| anyhow!("Invalid connection number: {}: {}", c, e))
                })
                .collect::<Result<HashSet<usize>>>()?;
            for c in &connections {
                graph.entry(*c).or_default().insert(node);
                graph.entry(node).or_default().insert(*c);
                increase_connection_count(&mut connection_to_nodes, *c, 1);
            }
            increase_connection_count(&mut connection_to_nodes, node, connections.len());
        }
        Ok((graph, connection_to_nodes))
    }

    fn find_middle_node(
        graph: &HashMap<usize, HashSet<usize>>,
        connection_to_nodes: &HashMap<usize, HashSet<usize>>,
    ) -> Option<usize> {
        let mut graph = graph.clone();
        let mut connection_to_nodes = connection_to_nodes.clone();

        while graph.len() > 1 {
            let corner_nodes = connection_to_nodes.remove(&2).unwrap_or_default().clone();
            connection_to_nodes.insert(2, HashSet::new());
            let middle_nodes = connection_to_nodes.remove(&3).unwrap_or_default().clone();
            connection_to_nodes.insert(3, HashSet::new());

            for node in corner_nodes.iter().chain(middle_nodes.iter()) {
                if let Some(neighbors) = graph.remove(node) {
                    for neighbor in neighbors {
                        decrease_connection_count_by_1(&mut connection_to_nodes, neighbor);
                        graph.get_mut(&neighbor).map(|n| n.remove(node));
                    }
                }
            }
        }

        graph.keys().next().copied()
    }

    fn build_square(
        graph: &HashMap<usize, HashSet<usize>>,
        start_node: usize,
    ) -> Result<HashMap<usize, (i32, i32)>> {
        let square_side = graph.len().isqrt();
        let mut coords = HashMap::<usize, (i32, i32)>::from([(start_node, (0, 0))]);
        let mut rev_coords = HashMap::<(i32, i32), usize>::from([((0, 0), start_node)]);

        let mut visited = HashSet::<usize>::new();

        let mut current = vec![start_node];
        let mut next: Vec<usize> = Vec::new();

        for step in (0..(2 * square_side - 1)) {
            next = Vec::new();
            let mut node = (0i32, 0i32);
            let mut range = 0..1;
            let node_link: &mut (i32, i32) = &mut node;
            let node_range: &mut std::ops::Range<usize> = &mut range;
            if step < square_side {
                *node_link = (step as i32, 0);
                *node_range = 0..(step + 1);
            } else {
                *node_link = (square_side as i32 - 1, (step - square_side + 1) as i32);
                *node_range = 0..(2 * square_side - 1 - step);
            }

            for (_, graph_node) in range.zip(current.iter().copied()) {
                coords.insert(graph_node, node);
                rev_coords.insert(node, graph_node);
                visited.insert(graph_node);
                node = (node.0 - 1, node.1 + 1);

                let mut neighbors = graph
                    .get(&graph_node)
                    .ok_or_else(|| anyhow!("Graph node {} not found in graph", graph_node))?
                    .iter()
                    .filter(|&n| !visited.contains(n))
                    .copied()
                    .collect::<Vec<_>>();

                if next.is_empty() {
                    next.extend(neighbors);
                    continue;
                } else if next.len() == 2 {
                    let tmp = next.clone();
                    next.clear();
                    if neighbors.contains(tmp.first().unwrap()) {
                        next.push(*tmp.last().unwrap());
                        next.push(*tmp.first().unwrap());
                    } else {
                        next.push(*tmp.first().unwrap());
                        next.push(*tmp.last().unwrap());
                    }
                }
                if next.last() == neighbors.first() {
                    next.push(*neighbors.last().unwrap());
                } else {
                    next.push(*neighbors.first().unwrap());
                }
            }
            current = next.clone();
        }

        Ok(coords)
    }

    fn checked_coords_match(
        coords: &HashMap<usize, (i32, i32)>,
        expected_coords: &HashMap<usize, (i32, i32)>,
    ) -> Option<(i32, i32)> {
        let (x1, y1) = coords.get(&1).unwrap_or(&(0, 0));
        let (expected_x1, expected_y1) = expected_coords.get(&1).unwrap_or(&(0, 0));

        let dx = expected_x1 - x1;
        let dy = expected_y1 - y1;

        let mut coord_2 = coords.get(&2).unwrap_or(&(0, 0)).clone();
        coord_2.0 += dx;
        coord_2.1 += dy;

        let mut coord_3 = coords.get(&3).unwrap_or(&(0, 0)).clone();
        coord_3.0 += dx;
        coord_3.1 += dy;

        if Some(coord_2) == expected_coords.get(&2).copied()
            && Some(coord_3) == expected_coords.get(&3).copied()
        {
            Some((dx, dy))
        } else {
            None
        }
    }

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        let (graph, connection_to_nodes) = read_graph_and_connection_counts(reader)?;
        let answer = find_middle_node(&graph, &connection_to_nodes).unwrap_or(0);
        println!("Square side: {}", graph.len().isqrt());

        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(6, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(
        reader: R,
        known_coords: &HashMap<usize, (i32, i32)>,
        req: usize,
    ) -> Result<String> {
        let (graph, connection_to_nodes) = read_graph_and_connection_counts(reader)?;
        let corner_node = connection_to_nodes
            .get(&2)
            .and_then(|s| s.iter().next())
            .copied()
            .ok_or_else(|| anyhow!("No corner node found"))?;

        let square_coords = build_square(&graph, corner_node)?;

        let identity: fn(i32, i32) -> (i32, i32) = |x, y| (x, y);
        let rotate_90: fn(i32, i32) -> (i32, i32) = |x, y| (-y, x);
        let rotate_180: fn(i32, i32) -> (i32, i32) = |x, y| (-x, -y);
        let rotate_270: fn(i32, i32) -> (i32, i32) = |x, y| (y, -x);
        let flip_horizontal: fn(i32, i32) -> (i32, i32) = |x, y| (-x, y);
        let flip_vertical: fn(i32, i32) -> (i32, i32) = |x, y| (x, -y);
        let flip_across_diagonal: fn(i32, i32) -> (i32, i32) = |x, y| (y, x);
        let flip_across_other_diagonal: fn(i32, i32) -> (i32, i32) = |x, y| (-y, -x);

        let transformations = [
            identity,
            rotate_90,
            rotate_180,
            rotate_270,
            flip_horizontal,
            flip_vertical,
            flip_across_diagonal,
            flip_across_other_diagonal,
        ];

        for transformation in transformations.iter() {
            let transformed_coords = square_coords
                .iter()
                .map(|(&node, &(x, y))| (node, transformation(x, y)))
                .collect::<HashMap<_, _>>();

            if let Some((dx, dy)) = checked_coords_match(&transformed_coords, known_coords) {
                let req_coord = transformed_coords.get(&req).ok_or_else(|| {
                    anyhow!(
                        "Requested node {} not found in transformed coordinates",
                        req
                    )
                })?;
                println!(
                    "Found matching transformation for requested node {}: {:?} with offset ({}, {}) result is: ({}, {})",
                    req, req_coord, dx, dy, req_coord.0 + dx, req_coord.1 + dy
                );
                return Ok(format!("{},{}", req_coord.0 + dx, req_coord.1 + dy));
            }
        }
        println!("Square coordinates: {:?}", square_coords);

        Ok("0".to_string())
    }

    let test_coords =
        HashMap::<usize, (i32, i32)>::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
    assert_eq!(
        "12,22",
        part2(BufReader::new(TEST.as_bytes()), &test_coords, 7)?
    );

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let known_coords =
        HashMap::<usize, (i32, i32)>::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let result = time_snippet!(part2(input_file, &known_coords, 2026)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
