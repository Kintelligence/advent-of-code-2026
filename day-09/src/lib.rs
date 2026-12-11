use std::collections::VecDeque;

use shared::{grid::Grid, points::directions::CARDINALS, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut grid = parse(_input);

    let mut queue = VecDeque::new();

    for point in grid.points() {
        queue.push_back(point);
    }

    while let Some(point) = queue.pop_front() {
        if let Tile::Empty = grid[point] {
            let mut free: u8 = 0;
            let mut connections: u8 = 0;
            for (i, &direction) in CARDINALS.iter().enumerate() {
                if let Some(n_point) = grid.go(point, direction) {
                    match grid[n_point] {
                        Tile::Empty => free |= 0b1 << i,
                        Tile::Trace(n_trace) => {
                            if (n_trace & 0b1 << (i + 2) % 4) > 0 {
                                connections |= 0b1 << i;
                            }
                        }
                        _ => (),
                    }
                }
            }

            let result = match (connections.count_ones(), free.count_ones()) {
                (2, _) => connections,
                (1, 1) => free | connections,
                (0, 2) => free,
                _ => continue,
            };

            grid[point] = Tile::Trace(result);
            for neighbour in grid.adjacent_four(point) {
                queue.push_back(neighbour);
            }
        }
    }

    for point in grid.points() {
        queue.push_back(point);
    }

    let mut result = 0;
    for point in grid.points() {
        if let Tile::Trace(connections) = grid[point] {
            for i in 0..CONNECTIONS.len() {
                if connections == CONNECTIONS[i] {
                    result += COSTS[i] * (1 + (point.x * 1000) + point.y);
                }
            }
        }
    }

    result.into()
}

fn parse(input: &str) -> Grid<Tile> {
    let mut vec = Vec::new();
    let mut height = 0;

    for line in input.lines() {
        let mut bytes = line.bytes();

        while let Some(byte) = bytes.next() {
            vec.push(match byte {
                b'#' => Tile::Obstacle,
                b'.' => Tile::Empty,
                b'|' => Tile::Trace(CONNECTIONS[0]),
                b'-' => Tile::Trace(CONNECTIONS[1]),
                b'F' => Tile::Trace(CONNECTIONS[2]),
                b'7' => Tile::Trace(CONNECTIONS[3]),
                b'L' => Tile::Trace(CONNECTIONS[4]),
                b'J' => Tile::Trace(CONNECTIONS[5]),
                _ => panic!(),
            });
        }

        height += 1;
    }

    Grid::from(vec, height)
}

const CONNECTIONS: [u8; 6] = [0b0101, 0b1010, 0b0110, 0b1100, 0b0011, 0b1001];
const COSTS: [usize; 6] = [2, 3, 5, 7, 11, 13];

#[derive(Copy, Clone)]
enum Tile {
    Obstacle,
    Empty,
    Trace(u8),
}

impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstacle => write!(f, "#"),
            Self::Empty => write!(f, "."),
            Self::Trace(connections) => match connections {
                0b0101 => write!(f, "│"),
                0b1010 => write!(f, "─"),
                0b0110 => write!(f, "┌"),
                0b1100 => write!(f, "┐"),
                0b0011 => write!(f, "└"),
                0b1001 => write!(f, "┘"),
                _ => write!(f, "?"),
            },
        }
    }
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 1853455)]
    #[test_case(include_str!("_input.txt"), 1853455)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    Solution::None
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
