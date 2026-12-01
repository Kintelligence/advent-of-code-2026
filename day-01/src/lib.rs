use std::collections::HashMap;

use shared::{parse::Parsable, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|line| line.bytes().next_number().unwrap())
        .collect()
}

fn count_ids(ids: Vec<u32>) -> HashMap<u32, u32> {
    let mut map = HashMap::new();

    for id in ids {
        if let Some(count) = map.get_mut(&id) {
            *count += 1;
        } else {
            map.insert(id, 1);
        }
    }
    map
}

pub fn part_1(_input: &str) -> Solution {
    let ids = parse(_input);
    solve_1(ids).into()
}

fn solve_1(ids: Vec<u32>) -> u32 {
    let map = count_ids(ids);
    let mut list: Vec<(&u32, &u32)> = map.iter().collect();
    list.sort_unstable_by_key(|a| a.1);
    list.iter()
        .rev()
        .take(3)
        .map(|&a| *a.0)
        .fold(1, |acc, x| acc * x)
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 186276)]
    fn example_input(input: &str, expected: u32) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let ids = parse(_input);
    solve_2(ids).into()
}

fn solve_2(ids: Vec<u32>) -> u32 {
    let map = count_ids(ids);
    let mut list: Vec<(&u32, &u32)> = map.iter().collect();
    list.sort_unstable_by_key(|a| a.1);
    list.iter().take(3).map(|&a| *a.0).fold(1, |acc, x| acc * x)
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 193050)]
    fn example_input(input: &str, expected: u32) {
        assert_eq!(part_2(input), expected.into());
    }
}
