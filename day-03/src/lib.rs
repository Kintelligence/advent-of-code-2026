use shared::{grid::Grid, points::point::Point, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

fn parse(input: &str) -> (Grid<bool>, Vec<Point>) {
    let mut vec = Vec::new();
    let mut points = Vec::new();
    let mut y = 0;

    for line in input.lines() {
        for (x, byte) in line.bytes().enumerate() {
            if byte == b'#' {
                vec.push(true);
                points.push(Point::new(x, y));
            } else {
                vec.push(false);
            }
        }
        y += 1;
    }

    (Grid::from(vec, y), points)
}

pub fn part_1(_input: &str) -> Solution {
    let (grid, points) = parse(_input);
    let mut count = 0;

    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            if a.y != b.y {
                break;
            };

            let side_lenght = b.x - a.x;

            if a.y + side_lenght < grid.height
                && grid[(a.x, a.y + side_lenght)]
                && grid[(b.x, a.y + side_lenght)]
            {
                count += 1;
            }
        }
    }

    count.into()
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_1.txt"), 1)]
    #[test_case(include_str!("_test_2.txt"), 1)]
    #[test_case(include_str!("_test_3.txt"), 1)]
    #[test_case(include_str!("_test_4.txt"), 1)]
    #[test_case(include_str!("_test_5.txt"), 2)]
    #[test_case(include_str!("_test_6.txt"), 2)]
    #[test_case(include_str!("_test_7.txt"), 2)]
    #[test_case(include_str!("_test_8.txt"), 2)]
    #[test_case(include_str!("_test_9.txt"), 5)]
    #[test_case(include_str!("_test_10.txt"), 30)]
    #[test_case(include_str!("_input.txt"), 309)]
    fn example_input(input: &str, expected: i32) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let (grid, points) = parse(_input);
    let mut count = 0;

    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            if b.x <= a.x {
                continue;
            }

            let d_x = b.y - a.y;
            let d_y = b.x - a.x;

            if d_x <= a.x
                && d_y + b.y < grid.height
                && grid[(a.x - d_x, a.y + d_y)]
                && grid[(b.x - d_x, b.y + d_y)]
            {
                count += 1;
            }
        }
    }

    count.into()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_1.txt"), 1)]
    #[test_case(include_str!("_test_11.txt"), 1)]
    #[test_case(include_str!("_test_12.txt"), 1)]
    #[test_case(include_str!("_test_13.txt"), 1)]
    #[test_case(include_str!("_test_14.txt"), 6)]
    #[test_case(include_str!("_test_15.txt"), 6)]
    #[test_case(include_str!("_test_16.txt"), 5)]
    #[test_case(include_str!("_test_17.txt"), 196)]
    #[test_case(include_str!("_input.txt"), 1321)]
    fn example_input(input: &str, expected: i32) {
        assert_eq!(part_2(input), expected.into());
    }
}
