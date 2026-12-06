use shared::{
    Solution::None,
    misc::{switching_state::SwitchingState, translator::Translator},
    parse::Parsable,
    points::ipoint::IPoint,
    *,
};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let (lights, _) = parse(_input);

    let mut visited = vec![false; lights.len()];

    let mut state = SwitchingState::new(
        find_corners(&(0..lights.len()).collect(), &lights),
        Vec::new(),
    );

    for index in state.current().iter() {
        visited[*index] = true;
    }

    while state.current().len() > 1 {
        let (current, next) = state.states();
        for index in current.iter() {
            for neighbour in lights[*index].neighbours.iter().filter_map(|&n| n) {
                if !visited[neighbour] {
                    visited[neighbour] = true;
                    next.push(neighbour);
                }
            }
        }

        current.clear();
        state.switch();
    }

    if let Some(index) = state.current().first() {
        return lights[*index].id.into();
    }

    None
}

fn find_corners(candidates: &Vec<usize>, lights: &Vec<Light>) -> Vec<usize> {
    let mut corners = Vec::new();
    for &index in candidates {
        let connections = lights[index].neighbours.iter().filter_map(|&n| n).count();

        if connections == 2 {
            corners.push(index);
        }
    }

    corners
}

fn parse(input: &str) -> (Vec<Light>, Translator<usize>) {
    let mut translator = Translator::new();
    let mut vec = Vec::new();

    for line in input.lines() {
        let mut bytes = line.bytes();
        if let Some(id) = bytes.next_number() {
            let index = translator.translate(id);

            if index >= vec.len() {
                vec.push(Light {
                    id: id,
                    neighbours: [Option::None; 4],
                });
            }

            while let Some(con_id) = bytes.next_number() {
                let con_index = translator.translate(con_id);
                if con_index >= vec.len() {
                    vec.push(Light {
                        id: con_id,
                        neighbours: [Option::None; 4],
                    });
                }

                for (from, to) in [(index, con_index), (con_index, index)] {
                    let left = &mut vec[from];
                    for i in 0..4 {
                        if left.neighbours[i].is_none() {
                            left.neighbours[i] = Some(to);
                            break;
                        }
                    }
                }
            }
        }
    }
    (vec, translator)
}

struct Light {
    id: usize,
    neighbours: [Option<usize>; 4],
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 6)]
    #[test_case(include_str!("_input.txt"), 854)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    solve_2(
        _input,
        [1, 2, 3],
        [
            IPoint::new(47, 30),
            IPoint::new(29, 59),
            IPoint::new(56, 35),
        ],
        2026,
    )
    .into()
}

fn solve_2(input: &str, real_ids: [usize; 3], real_points: [IPoint; 3], target: usize) -> IPoint {
    let (lights, mut translator) = parse(input);
    let mut points: Vec<Option<IPoint>> = vec![Option::None; lights.len()];
    let mut visited = vec![false; lights.len()];

    let real_indexes = real_ids.map(|id| translator.translate(id));
    let target_id = translator.translate(target);
    let start = find_first_corner(&(0..lights.len()).collect(), &lights).unwrap();
    points[start] = Some(IPoint::new(0, 0));
    visited[start] = true;

    let mut state = SwitchingState::new(
        lights[start].neighbours.iter().filter_map(|&n| n).collect(),
        Vec::new(),
    );

    for index in state.current().iter() {
        visited[*index] = true;
    }

    let mut flag = true;

    while state.current().len() > 0 {
        let (current, next) = state.states();
        for index in current.iter() {
            let mut max_y = 0;
            let mut max_x = 0;
            for neighbour in lights[*index].neighbours.iter().filter_map(|&n| n) {
                if let Some(point) = points[neighbour] {
                    max_x = max_x.max(point.x);
                    max_y = max_y.max(point.y);
                } else if visited[neighbour] == false {
                    next.push(neighbour);
                    visited[neighbour] = true;
                }
            }

            points[*index] = match (max_x, max_y) {
                (0, 0) => {
                    if flag {
                        flag = false;
                        Some(IPoint::new(0, 1))
                    } else {
                        Some(IPoint::new(1, 0))
                    }
                }
                (0, _) => Some(IPoint::new(0, max_y + 1)),
                (_, 0) => Some(IPoint::new(max_x + 1, 0)),
                (_, _) => Some(IPoint::new(max_x, max_y)),
            };
        }

        if real_indexes.iter().all(|&index| points[index].is_some()) && points[target_id].is_some()
        {
            break;
        }

        current.clear();
        state.switch();
    }

    let target_point = points[target_id].unwrap();
    let virtual_points = real_indexes.map(|index| points[index].unwrap());

    let virtual_delta = virtual_points[1] - virtual_points[0];
    let real_delta = real_points[1] - real_points[0];
    let offset = target_point - virtual_points[0];
    let transformations = [
        (1, 0, 1, 0),
        (-1, 0, 1, 0),
        (1, 0, -1, 0),
        (-1, 0, -1, 0),
        (0, 1, 0, 1),
        (0, -1, 0, 1),
        (0, 1, 0, -1),
        (0, -1, 0, -1),
    ];

    for transformation in transformations {
        if virtual_delta.transform(transformation) == real_delta {
            return real_points[0] + offset.transform(transformation);
        }
    }

    panic!("no solution found");
}

fn find_first_corner(candidates: &Vec<usize>, lights: &Vec<Light>) -> Option<usize> {
    for &index in candidates {
        let connections = lights[index].neighbours.iter().filter_map(|&n| n).count();

        if connections == 2 {
            return Some(index);
        }
    }
    Option::None
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 12, 22)]
    fn example_input(input: &str, expected_x: isize, expected_y: isize) {
        let point = solve_2(
            input,
            [1, 2, 3],
            [
                IPoint::new(11, 20),
                IPoint::new(10, 22),
                IPoint::new(12, 20),
            ],
            7,
        );

        assert_eq!(point, IPoint::new(expected_x, expected_y).into());
    }

    #[test_case(include_str!("_input.txt"), 45, 57)]
    fn real_input(input: &str, expected_x: isize, expected_y: isize) {
        assert_eq!(part_2(input), IPoint::new(expected_x, expected_y).into());
    }
}
