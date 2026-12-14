use std::collections::VecDeque;

use fxhash::FxHashMap as HashMap;
use shared::grid::edges::{EdgeGridTranslator, OuterEdge};
use shared::points::directions::Direction::East;
use shared::points::directions::Direction::West;
use shared::points::directions::{CARDINALS, Direction};
use shared::points::point::Point;
use shared::{Solution::None, grid::Grid, *};
extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let rooms = parse(_input);

    let mut warehouse = Warehouse::new(rooms);
    warehouse.fill_paths_to_level(8);

    let paths = warehouse.find_paths_on_level('T', 9);

    paths
        .iter()
        .filter(|path| path.contains(East) && path.contains(West))
        .map(|path| path.cost - 1)
        .min()
        .into()
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 19472200)]
    #[test_case(include_str!("_input.txt"), 1006568162718594)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    None
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 30)]
    fn example_input(input: &str, expected: u32) {
        assert_eq!(part_2(input), expected.into());
    }
}

fn parse(input: &str) -> Vec<Room> {
    let mut rooms = Vec::new();
    let mut lines = input.lines();

    while let Some(line) = lines.next() {
        let mut chars = line.chars();
        if let Some(id) = chars.nth(6) {
            if let Some(room) = Room::parse(id, &mut lines) {
                rooms.push(room);
            }
        }
    }

    rooms
}

#[derive(Debug, Clone)]
struct Room {
    recursive: Grid<char>,
    mundane: Grid<bool>,
    id: char,
}

impl Room {
    pub fn parse<'a>(id: char, lines: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
        let mut recursive_vec = Vec::new();
        let mut height = 0;

        lines.next();

        while let Some(line) = lines.next() {
            let mut empty = true;
            let mut chars = line.chars();
            while let Some(char) = chars.next() {
                empty = false;
                recursive_vec.push(char);
            }
            if empty {
                break;
            }
            height += 1;
        }

        if height == 0 {
            return Option::None;
        }

        let recursive = Grid::from(recursive_vec, height);
        let mut mundane_vec = Vec::new();
        height = 0;

        while let Some(line) = lines.next() {
            let mut empty = true;
            let mut chars = line.chars();
            while let Some(char) = chars.next() {
                empty = false;
                mundane_vec.push(char == '.');
            }
            if empty {
                break;
            }
            height += 1;
        }

        lines.next();

        if height == 0 {
            return Option::None;
        }

        let mundane = Grid::from(mundane_vec, height);

        Some(Room {
            mundane,
            recursive,
            id,
        })
    }

    pub fn find_mundane_paths(&self) -> Vec<Path> {
        let mut paths = Vec::new();
        let width = self.mundane.width;
        let edges = [
            (Direction::North, Point::new(width / 2, 0)),
            (Direction::East, Point::new(width - 1, width / 2)),
            (Direction::South, Point::new(width / 2, width - 1)),
            (Direction::West, Point::new(0, width / 2)),
        ];

        for i in 0..3 {
            let mut costs = Grid::same_size_with(&self.mundane, usize::MAX);
            self.fill_cost_grid(edges[i].1, 1, &mut costs);
            for n in i + 1..4 {
                let cost = costs[edges[n].1];
                if cost != usize::MAX {
                    paths.push(Path {
                        from: edges[i].0,
                        to: edges[n].0,
                        cost,
                        from_index: 0,
                        to_index: 0,
                    });
                }
            }
        }

        paths
    }

    fn fill_cost_grid(&self, point: Point, cost: usize, costs: &mut Grid<usize>) {
        costs[point] = cost;

        for direction in CARDINALS {
            if let Some(neighbour) = self.mundane.go_if_true(point, direction) {
                if costs[neighbour] == usize::MAX {
                    self.fill_cost_grid(neighbour, cost + 1, costs);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Path {
    cost: usize,
    from: Direction,
    to: Direction,
    from_index: usize,
    to_index: usize,
}

impl std::fmt::Debug for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({}:{}) -> ({}:{}): {}",
            self.from, self.from_index, self.to, self.to_index, self.cost
        )
    }
}

impl Path {
    pub fn go(&self, direction: Direction, index: usize) -> Option<(Direction, usize)> {
        if self.from == direction && self.from_index == index {
            return Some((self.to, self.to_index));
        }

        if self.to == direction && self.to_index == index {
            return Some((self.from, self.from_index));
        }

        Option::None
    }

    pub fn contains(&self, direction: Direction) -> bool {
        self.from == direction || self.to == direction
    }
}

#[derive(Debug)]
struct Warehouse {
    rooms: HashMap<char, PrecomputedRoom>,
    keys: Vec<char>,
    height: usize,
    width: usize,
}

impl Warehouse {
    fn new(rooms: Vec<Room>) -> Self {
        let mut dict = HashMap::default();
        let mut keys = Vec::new();
        let mut height = 0;
        let mut width = 0;
        for room in rooms {
            height = room.mundane.height;
            width = room.mundane.width;
            keys.push(room.id);
            dict.insert(
                room.id,
                PrecomputedRoom {
                    paths: vec![room.find_mundane_paths()],
                    room,
                },
            );
        }

        Self {
            rooms: dict,
            keys,
            height,
            width,
        }
    }

    pub fn fill_paths_to_level(&mut self, levels: usize) {
        for level in 1..=levels {
            for &id in self.keys.iter() {
                let paths = self.find_paths_on_level(id, level);
                self.rooms
                    .entry(id)
                    .and_modify(|room| room.paths.push(paths));
            }
        }
    }

    fn expand_index(&self, edge: OuterEdge, index: usize, level: usize) -> usize {
        let exp = (level - 1) as u32;
        match edge.from {
            Direction::North => index + self.width.pow(exp) * edge.index,
            Direction::East => index + self.height.pow(exp) * edge.index,
            Direction::South => index + self.width.pow(exp) * edge.index,
            Direction::West => index + self.height.pow(exp) * edge.index,
            _ => panic!("invalid edge from"),
        }
    }

    pub fn find_paths_on_level(&self, id: char, level: usize) -> Vec<Path> {
        let mut recursive_paths = Vec::new();

        let grid = &self.rooms[&id].room.recursive;
        let translator = EdgeGridTranslator::from(grid);

        let mut edges = Vec::new();
        for edge in grid.outer_edges() {
            for path in self.rooms[&grid[edge.point]].paths[level - 1].iter() {
                if path.from == edge.from {
                    edges.push((edge, path.from_index));
                }
                if path.to == edge.from {
                    edges.push((edge, path.to_index));
                }
            }
        }

        edges.sort_unstable();
        edges.dedup();

        for i in 0..edges.len() - 1 {
            let (from_edge, from_index) = edges[i];

            let costs =
                self.fill_recursive_costs(from_edge, from_index, level - 1, grid, &translator);

            for n in i + 1..edges.len() {
                let (to_edge, to_index) = edges[n];

                if let Some(&cost) = costs.get(&(
                    translator.translate_point(to_edge.point, to_edge.from),
                    to_index,
                )) {
                    recursive_paths.push(Path {
                        from: from_edge.from,
                        to: to_edge.from,
                        cost: cost,
                        from_index: self.expand_index(from_edge, from_index, level),
                        to_index: self.expand_index(to_edge, to_index, level),
                    });
                }
            }
        }

        recursive_paths
    }

    fn fill_recursive_costs(
        &self,
        edge: OuterEdge,
        index: usize,
        level: usize,
        grid: &Grid<char>,
        translator: &EdgeGridTranslator,
    ) -> HashMap<(usize, usize), usize> {
        let mut costs = HashMap::default();
        let mut queue = VecDeque::new();

        costs.insert(
            (translator.translate_point(edge.point, edge.from), index),
            0,
        );
        queue.push_back((edge.point, edge.from, index, 0));

        while let Some((point, from, index, cost)) = queue.pop_front() {
            if let Some(&previous_cost) =
                costs.get(&(translator.translate_point(point, from), index))
                && previous_cost < cost
            {
                continue;
            }

            for &path in self.rooms[&grid[point]].paths[level].iter() {
                if let Some((to, to_index)) = path.go(from, index) {
                    if let Some(&previous_cost) =
                        costs.get(&(translator.translate_point(point, to), to_index))
                        && previous_cost <= cost + path.cost
                    {
                        continue;
                    }

                    costs.insert(
                        (translator.translate_point(point, to), to_index),
                        cost + path.cost,
                    );

                    if let Some(next_point) = grid.go(point, to) {
                        queue.push_back((next_point, to.reverse(), to_index, cost + path.cost));
                    }
                }
            }
        }

        costs
    }
}

#[derive(Debug)]
struct PrecomputedRoom {
    room: Room,
    paths: Vec<Vec<Path>>,
}
