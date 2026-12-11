use std::collections::{BinaryHeap, HashMap};

use shared::{
    grid::Grid,
    points::{directions::CARDINALS, point::Point},
    *,
};

use crate::Tile::{Path, Wall};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let grids = parse(_input);

    let mut result = 1;
    for grid in grids {
        let mut sum = 0;
        let robots = find_robots(&grid);
        for robot in robots {
            let mut visited = Grid::same_size_with(&grid, false);
            if let Some(goal) = find_goal(robot, &grid, &mut visited) {
                let path = to_path_grid(&grid);
                let mut costs = Grid::same_size_with(&path, usize::MAX);
                fill_cost_grid(goal, 0, &path, &mut costs);
                sum += costs[robot];
            }
        }
        result *= sum;
    }

    result.into()
}

fn to_path_grid(grid: &Grid<Tile>) -> Grid<bool> {
    let mut path = Grid::same_size_with(grid, false);
    for point in grid.points() {
        if grid[point] != Wall {
            path[point] = true;
        }
    }
    path
}

fn fill_cost_grid(point: Point, cost: usize, grid: &Grid<bool>, costs: &mut Grid<usize>) {
    costs[point] = cost;

    for direction in CARDINALS {
        if let Some(neighbour) = grid.go_if_true(point, direction) {
            if costs[neighbour] == usize::MAX {
                fill_cost_grid(neighbour, cost + 1, grid, costs);
            }
        }
    }
}

fn find_robots(grid: &Grid<Tile>) -> Vec<Point> {
    let mut vec = Vec::new();
    for point in grid.points() {
        if grid[point] == Tile::Robot {
            vec.push(point);
        }
    }

    vec
}

fn find_goal(point: Point, grid: &Grid<Tile>, visited: &mut Grid<bool>) -> Option<Point> {
    visited[point] = true;

    for neighbour in grid.adjacent_four(point) {
        if grid[neighbour] == Tile::Goal {
            return Some(neighbour);
        }

        if grid[neighbour] == Path && !visited[neighbour] {
            if let Some(result) = find_goal(neighbour, grid, visited) {
                return Some(result);
            }
        }
    }

    Option::None
}

fn parse(input: &str) -> Vec<Grid<Tile>> {
    let mut lines = input.lines();
    let mut grids = Vec::new();
    let mut vec = Vec::new();
    let mut height = 0;

    while let Some(line) = lines.next() {
        let mut changes = false;
        let mut bytes = line.bytes();
        while let Some(byte) = bytes.next() {
            vec.push(match byte {
                b'.' => Tile::Path,
                b'#' => Tile::Wall,
                b'@' => Tile::Robot,
                b'S' => Tile::Goal,
                _ => continue,
            });

            changes = true;
        }

        height += 1;

        if !changes {
            grids.push(Grid::from(vec, height - 1));
            vec = Vec::new();
            height = 0;
        }
    }

    if height != 0 {
        grids.push(Grid::from(vec, height));
    }

    grids
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Wall,
    Robot,
    Goal,
}

impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Wall => write!(f, "▓"),
            Self::Robot => write!(f, "@"),
            Self::Goal => write!(f, "S"),
        }
    }
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 48384)]
    #[test_case(include_str!("_input.txt"), 38849740800)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let grids = parse(_input);

    let mut result = 1;
    for grid in grids {
        let robots = find_robots(&grid);
        let mut goals = Vec::new();
        for &robot in robots.iter() {
            if let Some(goal) = find_goal(robot, &grid, &mut Grid::same_size_with(&grid, false)) {
                goals.push(goal);
            } else {
                panic!("Failed to find goal for {}", robot);
            }
        }

        let path = to_path_grid(&grid);
        let mut costs = Grid::same_size_with(&path, usize::MAX);
        for &goal in goals.iter() {
            fill_cost_grid(goal, 0, &path, &mut costs);
        }

        if let Some(cost) = broadcast_find(robots, goals, &path, &costs) {
            result *= cost;
        }
    }

    result.into()
}

#[derive(PartialEq, Eq)]
struct Item {
    estimate: usize,
    cost: usize,
    points: Vec<Point>,
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Item {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .estimate
            .cmp(&self.estimate)
            .then_with(|| other.cost.cmp(&self.cost))
    }
}

impl Item {
    pub fn from(points: Vec<Point>, cost: usize, estimates: &Grid<usize>) -> Self {
        let estimate = dists(&points, estimates) + cost;
        Item {
            estimate,
            points,
            cost,
        }
    }
}

fn broadcast_find(
    froms: Vec<Point>,
    tos: Vec<Point>,
    grid: &Grid<bool>,
    estimates: &Grid<usize>,
) -> Option<usize> {
    let mut costs: HashMap<u128, usize> = HashMap::new();
    let mut queue: BinaryHeap<Item> = BinaryHeap::new();

    costs.insert(to_hash(&froms, &grid), 0);
    queue.push(Item::from(froms, 0, &estimates));

    let goal = to_hash(&tos, &grid);

    while let Some(item) = queue.pop() {
        let hash = to_hash(&item.points, &grid);
        if item.cost > costs[&hash] {
            continue;
        }

        if hash == goal {
            return Some(item.cost);
        }

        for direction in CARDINALS {
            let mut nexts = Vec::new();
            let mut moved = false;
            for &point in item.points.iter() {
                if let Some(next) = grid.go_if_true(point, direction) {
                    nexts.push(next);
                    moved = true;
                } else {
                    nexts.push(point);
                }
            }

            if !moved {
                continue;
            }

            let next_hash = to_hash(&nexts, &grid);
            if let Some(&next_cost) = costs.get(&next_hash)
                && next_cost <= item.cost + 1
            {
            } else {
                costs.insert(next_hash, item.cost + 1);
                queue.push(Item::from(nexts, item.cost + 1, &estimates));
            }
        }
    }

    Option::None
}

fn dists(points: &Vec<Point>, estimates: &Grid<usize>) -> usize {
    points.iter().map(|&point| estimates[point]).max().unwrap()
}

fn to_hash(points: &Vec<Point>, grid: &Grid<bool>) -> u128 {
    let max: u128 = (grid.height * grid.width) as u128;
    let mut result: u128 = 0;
    for point in points {
        if let Some(product) = result.checked_mul(max) {
            result = product + (point.x + grid.width * point.y) as u128;
        } else {
            panic!("too much entropy");
        }
    }
    result
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 11424)]
    #[test_case(include_str!("_input.txt"), 11424)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
