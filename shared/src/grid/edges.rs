use crate::{
    grid::{
        Grid,
        edges::Orientation::{Horizontal, Vertical},
    },
    points::{
        directions::Direction::{self, North, West},
        point::Point,
    },
};

pub struct EdgeGrid<T> {
    width: usize,
    height: usize,
    edges: Vec<T>,
}

pub struct EdgeGridTranslator {
    width: usize,
    height: usize,
}

impl EdgeGridTranslator {
    pub fn from<TGrid>(grid: &Grid<TGrid>) -> Self {
        let height = grid.height;
        let width = grid.width;
        EdgeGridTranslator { height, width }
    }

    pub fn new(height: usize, width: usize) -> Self {
        EdgeGridTranslator { height, width }
    }

    pub fn translate_point(&self, point: Point, direction: Direction) -> usize {
        self.translate_index(point.x, point.y, direction)
    }

    pub fn translate_index(&self, x: usize, y: usize, direction: Direction) -> usize {
        match direction {
            Direction::North => (self.width + 1) * self.height + y * (self.width) + x,
            Direction::East => y * (self.width + 1) + x + 1,
            Direction::South => (self.width + 1) * self.height + (y + 1) * (self.width) + x,
            Direction::West => y * (self.width + 1) + x,
            _ => panic!("unsuported direction"),
        }
    }
}

impl<T: Clone> EdgeGrid<T> {
    pub fn from<TGrid>(grid: &Grid<TGrid>, filled_with: T) -> Self {
        let height = grid.height;
        let width = grid.width;
        EdgeGrid {
            height,
            width,
            edges: vec![filled_with; (width + 1) * height + (height + 1) * width],
        }
    }

    pub fn fill(&mut self, fill: T) {
        self.edges.fill(fill);
    }
}

impl<T> EdgeGrid<T> {
    pub fn same_size_with<TNew>(&self, fill: TNew) -> EdgeGrid<TNew>
    where
        TNew: Clone,
    {
        EdgeGrid {
            width: self.width,
            height: self.height,
            edges: vec![fill; (self.width + 1) * self.height + (self.height + 1) * self.width],
        }
    }

    pub fn get_index(&self, x: usize, y: usize, direction: Direction) -> usize {
        match direction {
            Direction::North => (self.width + 1) * self.height + y * (self.width) + x,
            Direction::East => y * (self.width + 1) + x + 1,
            Direction::South => (self.width + 1) * self.height + (y + 1) * (self.width) + x,
            Direction::West => y * (self.width + 1) + x,
            _ => panic!("unsuported direction"),
        }
    }

    pub fn edges(&self) -> Edges {
        Edges {
            orientation: Horizontal,
            height: self.height,
            width: self.width,
            x: 0,
            y: 0,
        }
    }

    pub fn outer_edges(&self) -> OuterEdges {
        OuterEdges {
            direction: North,
            height: self.height,
            width: self.width,
            i: 0,
        }
    }
}

impl<T> EdgeGrid<T>
where
    T: std::fmt::Debug,
{
    pub fn print_debug(&self, unit_width: usize) -> String {
        let mut str = String::new();

        for y in 0..self.height {
            str.push_str("     ");
            for x in 0..self.width {
                str.push_str(&format!(
                    "{:width$?} ",
                    &self[(x, y, North)],
                    width = unit_width,
                ));
            }
            str.push('\n');

            str.push_str(&format!("{:3} ", y % 1000));
            for x in 0..=self.width {
                str.push_str(&format!(
                    "{:width$?} ",
                    &self[(x, y, West)],
                    width = unit_width,
                ));
            }
            str.push('\n');
        }

        str.push_str("     ");
        for x in 0..self.width {
            str.push_str(&format!(
                "{:width$?} ",
                &self[(x, self.height, North)],
                width = unit_width,
            ));
        }
        str.push('\n');

        str.push_str("    ");
        for x in 0..self.width {
            str.push_str(&format!(
                "{:<width$} ",
                x % (10usize.pow(unit_width as u32)),
                width = unit_width,
            ));
        }

        str.push('\n');
        str
    }
}

impl<T> std::ops::Index<(Point, Direction)> for EdgeGrid<T> {
    fn index(&self, index: (Point, Direction)) -> &T {
        self.edges
            .index(self.get_index(index.0.x, index.0.y, index.1))
    }

    type Output = T;
}

impl<T> std::ops::Index<(usize, usize, Direction)> for EdgeGrid<T> {
    fn index(&self, index: (usize, usize, Direction)) -> &T {
        self.edges.index(self.get_index(index.0, index.1, index.2))
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(Point, Direction)> for EdgeGrid<T> {
    fn index_mut(&mut self, index: (Point, Direction)) -> &mut T {
        self.edges
            .index_mut(self.get_index(index.0.x, index.0.y, index.1))
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl Orientation {
    pub fn before(&self) -> Direction {
        match self {
            Orientation::Horizontal => Direction::West,
            Orientation::Vertical => Direction::North,
        }
    }

    pub fn after(&self) -> Direction {
        match self {
            Orientation::Horizontal => Direction::East,
            Orientation::Vertical => Direction::South,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub orientation: Orientation,
    pub before: Option<Point>,
    pub after: Option<Point>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OuterEdge {
    pub point: Point,
    pub index: usize,
    pub from: Direction,
}

impl std::fmt::Debug for OuterEdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({}, {}): {}, {}",
            self.point.x, self.point.y, self.from, self.index
        )
    }
}

pub struct Edges {
    pub height: usize,
    pub width: usize,
    pub x: usize,
    pub y: usize,
    pub orientation: Orientation,
}

impl Iterator for Edges {
    type Item = Edge;

    fn next(&mut self) -> Option<Self::Item> {
        if self.orientation == Horizontal {
            if self.x >= self.width + 1 {
                self.x = 0;
                self.y += 1;
            }

            if self.y >= self.height {
                self.x = 0;
                self.y = 0;
                self.orientation = Vertical;
            } else {
                return Some(Edge {
                    orientation: self.orientation,
                    before: Some(Point::new(self.x, self.y)),
                    after: if self.x == self.width {
                        None
                    } else {
                        Some(Point::new(self.x + 1, self.y))
                    },
                });
            }
        }

        if self.x >= self.width {
            self.x = 0;
            self.y += 1;
        }

        if self.y >= self.height + 1 {
            return None;
        }

        return Some(Edge {
            orientation: self.orientation,
            before: Some(Point::new(self.x, self.y)),
            after: if self.y == self.height {
                None
            } else {
                Some(Point::new(self.x, self.y + 1))
            },
        });
    }
}

pub struct OuterEdges {
    pub height: usize,
    pub width: usize,
    pub i: usize,
    pub direction: Direction,
}

impl Iterator for OuterEdges {
    type Item = OuterEdge;

    fn next(&mut self) -> Option<Self::Item> {
        match (self.i, self.direction) {
            (i, Direction::North) if i == self.width => {
                self.i = 0;
                self.direction = Direction::East;
            }
            (i, Direction::East) if i == self.height => {
                self.i = 0;
                self.direction = Direction::South;
            }
            (i, Direction::South) if i == self.width => {
                self.i = 0;
                self.direction = Direction::West;
            }
            (i, Direction::West) if i == self.height => {
                return Option::None;
            }
            (_, _) => (),
        }

        let edge = match self.direction {
            Direction::North => OuterEdge {
                from: self.direction,
                point: Point::new(self.i, 0),
                index: self.i,
            },
            Direction::East => OuterEdge {
                from: self.direction,
                point: Point::new(self.width - 1, self.i),
                index: self.i,
            },
            Direction::South => OuterEdge {
                from: self.direction,
                point: Point::new(self.i, self.height - 1),
                index: self.i,
            },
            Direction::West => OuterEdge {
                from: self.direction,
                point: Point::new(0, self.i),
                index: self.i,
            },
            _ => return Option::None,
        };

        self.i += 1;

        Some(edge)
    }
}

#[cfg(test)]
mod edge_grid_translator_tests {
    use crate::{grid::edges::EdgeGridTranslator, points::directions::Direction};
    use test_case::test_case;

    #[test_case(3, 3, 0, 0, Direction::West, 0)]
    #[test_case(3, 3, 1, 0, Direction::West, 1)]
    #[test_case(3, 3, 0, 0, Direction::East, 1)]
    #[test_case(3, 3, 0, 0, Direction::North, 12)]
    #[test_case(3, 3, 0, 0, Direction::South, 15)]
    #[test_case(3, 3, 0, 1, Direction::South, 18)]
    #[test_case(3, 3, 0, 1, Direction::South, 18)]
    #[test_case(3, 3, 0, 2, Direction::South, 21)]
    fn example_input(
        height: usize,
        width: usize,
        x: usize,
        y: usize,
        direction: Direction,
        expected: usize,
    ) {
        let translator = EdgeGridTranslator::new(height, width);
        assert_eq!(translator.translate_index(x, y, direction), expected);
    }
}
