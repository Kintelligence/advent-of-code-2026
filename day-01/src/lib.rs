use std::collections::HashMap;

use shared::{parse::Parsable, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|line| line.bytes().next_number().unwrap())
        .collect()
}

fn count_ids(ids: &Vec<usize>) -> Vec<(usize, usize)> {
    let mut map: HashMap<usize, usize> = HashMap::new();

    for id in ids {
        if let Some(count) = map.get_mut(id) {
            *count += 1;
        } else {
            map.insert(*id, 1);
        }
    }
    map.iter().map(|a| (*a.0, *a.1)).collect()
}

fn vec_count_ids(ids: &Vec<usize>) -> Vec<usize> {
    let mut counts: Vec<usize> = vec![0; 1000];
    for &id in ids {
        counts[id] += 1;
    }
    counts
}

pub fn part_1(_input: &str) -> Solution {
    let ids = parse(_input);
    solve_1(ids).into()
}

fn solve_1(ids: Vec<usize>) -> usize {
    let list = vec_count_ids(&ids);
    list.iter()
        .filter(|&&a| a != 0)
        .enumerate()
        .collect::<Vec<_>>()
        .select_nth_unstable_by(2, |a, b| a.1.cmp(b.1))
        .2
        .iter()
        .map(|&a| a.0)
        .product()
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 186276)]
    #[test_case(include_str!("_input.txt"), 558775350)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let ids = parse(_input);
    solve_2(ids).into()
}

fn solve_2(ids: Vec<usize>) -> usize {
    let list = vec_count_ids(&ids);
    list.iter()
        .filter(|&&a| a != 0)
        .enumerate()
        .collect::<Vec<_>>()
        .select_nth_unstable_by(2, |a, b| b.1.cmp(a.1))
        .2
        .iter()
        .map(|&a| a.0)
        .product()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 193050)]
    #[test_case(include_str!("_input.txt"), 85599756)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
