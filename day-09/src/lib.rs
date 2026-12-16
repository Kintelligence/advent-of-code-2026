use shared::{
    grid::{Grid, edges::Edge},
    points::{
        connections::Connection,
        directions::{CARDINALS, Direction},
        point::Point,
    },
    *,
};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut grid = parse(_input);
    let mut queue = Vec::new();
    for point in grid.points() {
        queue.push(point);
    }

    extend_paths_simple(&mut queue, &mut grid);
    get_cost(&grid).into()
}

fn get_cost(grid: &Grid<Tile>) -> usize {
    let mut result = 0;
    for point in grid.points() {
        if let Tile::Trace(connection) = grid[point] {
            result += (1 + (point.x * 1000) + point.y)
                * match connection {
                    Connection::NorthSouth => 2,
                    Connection::EastWest => 3,
                    Connection::EastSouth => 5,
                    Connection::SouthWest => 7,
                    Connection::NorthEast => 11,
                    Connection::NorthWest => 13,
                };
        }
    }
    result
}

fn extend_paths_simple(queue: &mut Vec<Point>, grid: &mut Grid<Tile>) -> usize {
    let mut changes = 0;
    while let Some(point) = queue.pop() {
        if let Tile::Empty = grid[point] {
            let mut free: u8 = 0;
            let mut connections: u8 = 0;
            for (i, &direction) in CARDINALS.iter().enumerate() {
                if let Some(n_point) = grid.go(point, direction) {
                    match grid[n_point] {
                        Tile::Empty => free |= 0b1 << i,
                        Tile::Trace(connection) => {
                            if connection.contains(direction.reverse()) {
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

            changes += 1;
            grid[point] = Tile::Trace(mask_to_connection(result));
            for (i, &direction) in CARDINALS.iter().enumerate() {
                if (free & 0b1 << i) > 0 {
                    queue.push(point.go(direction));
                }
            }
        }
    }
    changes
}

fn mask_to_connection(mask: u8) -> Connection {
    match mask {
        0b0101 => Connection::NorthSouth,
        0b1010 => Connection::EastWest,
        0b0110 => Connection::EastSouth,
        0b1100 => Connection::SouthWest,
        0b0011 => Connection::NorthEast,
        0b1001 => Connection::NorthWest,
        _ => panic!("unsupported mask"),
    }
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
                b'|' => Tile::Trace(Connection::NorthSouth),
                b'-' => Tile::Trace(Connection::EastWest),
                b'F' => Tile::Trace(Connection::EastSouth),
                b'7' => Tile::Trace(Connection::SouthWest),
                b'L' => Tile::Trace(Connection::NorthEast),
                b'J' => Tile::Trace(Connection::NorthWest),
                _ => panic!(),
            });
        }

        height += 1;
    }

    Grid::from(vec, height)
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Tile {
    Obstacle,
    Empty,
    Trace(Connection),
}

impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstacle => write!(f, "#"),
            Self::Empty => write!(f, "."),
            Self::Trace(connection) => connection.fmt(f),
        }
    }
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 1853455)]
    #[test_case(include_str!("_input.txt"), 8072985006)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let mut grid = parse(_input);
    let mut queue = Vec::new();
    for point in grid.points() {
        queue.push(point);
    }

    extend_paths_simple(&mut queue, &mut grid);
    let mut segments = Vec::new();
    let mut remaining = grid.vec.iter().filter(|tile| **tile == Tile::Empty).count();

    while remaining > 0 {
        segments.clear();

        find_segments(&grid, &mut segments);
        let mut offset = 0;

        for i in 0..segments.len() {
            let segment = segments[i - offset];
            for (edge, opposite) in [(segment.from, segment.to), (segment.to, segment.from)] {
                let point = edge.point.go(edge.from);
                let illegal = opposite.point.go(opposite.from);
                let mut options = Vec::new();
                for direction in edge.from.reverse().other_cardinals() {
                    if can_have_connection(point, illegal, direction, &grid) {
                        options.push(direction);
                    }
                }

                if options.len() == 1
                    && let Some(connecting_direction) = options.pop()
                {
                    remaining -= 1;
                    grid[point] = Tile::Trace(
                        Connection::from(connecting_direction, edge.from.reverse()).unwrap(),
                    );

                    let new_edge = Edge {
                        point,
                        from: connecting_direction,
                    };

                    if let Some((n, connecting_segment)) = segments
                        .iter()
                        .enumerate()
                        .find(|(_, seg)| seg.from == new_edge || seg.to == new_edge)
                    {
                        if connecting_segment.from == new_edge {
                            segments[n].from = opposite;
                        } else {
                            segments[n].to = opposite;
                        }
                        segments.remove(i - offset);
                        offset += 1;
                    } else {
                        if segment.from == edge {
                            segments[i - offset].from = new_edge;
                        } else {
                            segments[i - offset].to = new_edge;
                        }
                    }

                    for direction in edge.from.reverse().other_cardinals() {
                        if let Some(neighbour) = grid.go(point, direction)
                            && let Tile::Empty = grid[neighbour]
                        {
                            queue.push(neighbour);
                        }
                    }
                }
            }
        }

        remaining -= extend_paths_simple(&mut queue, &mut grid);
    }

    get_cost(&grid).into()
}

fn can_have_connection(
    point: Point,
    illegal_connection: Point,
    to: Direction,
    grid: &Grid<Tile>,
) -> bool {
    if let Some(next) = grid.go(point, to) {
        if illegal_connection == next {
            return false;
        }

        match grid[next] {
            Tile::Obstacle => return false,
            Tile::Trace(connection) => return connection.contains(to.reverse()),
            Tile::Empty => return true,
        }
    }

    false
}

#[derive(Debug, Clone, Copy)]
struct Segment {
    from: Edge,
    to: Edge,
}

fn find_segments(grid: &Grid<Tile>, segments: &mut Vec<Segment>) {
    let mut seen = Grid::same_size_with(grid, false);

    for point in grid.points() {
        if seen[point] {
            continue;
        }

        if let Tile::Trace(connection) = grid[point] {
            segments.push(get_segment(point, connection, grid, &mut seen));
        }
    }
}

fn get_segment(
    point: Point,
    connection: Connection,
    grid: &Grid<Tile>,
    seen: &mut Grid<bool>,
) -> Segment {
    seen[point] = true;
    let (from, to) = connection.directions();
    let from_end = get_segment_end(point.go(from), from, grid, seen);
    let to_end = get_segment_end(point.go(to), to, grid, seen);

    Segment {
        from: from_end.unwrap_or(Edge { point, from: from }),
        to: to_end.unwrap_or(Edge { point, from: to }),
    }
}

fn get_segment_end(
    mut point: Point,
    mut from: Direction,
    grid: &Grid<Tile>,
    seen: &mut Grid<bool>,
) -> Option<Edge> {
    let mut edge = None;
    while let Tile::Trace(connection) = grid[point] {
        if seen[point] {
            return None;
        }

        seen[point] = true;

        if let Some(next_direction) = connection.go(from.reverse())
            && let Some(next_point) = grid.go(point, next_direction)
        {
            edge = Some(Edge {
                point,
                from: next_direction,
            });
            point = next_point;
            from = next_direction;
        } else {
            panic!("broken map");
        }
    }

    return edge;
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 2663193)]
    #[test_case(include_str!("_input.txt"), 8701547557)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
