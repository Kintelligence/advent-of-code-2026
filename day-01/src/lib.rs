use shared::{parse::Parsable, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|line| line.bytes().next_number().unwrap())
        .collect()
}

fn map(ids: &Vec<usize>) -> Vec<usize> {
    let mut counts: Vec<usize> = vec![0; 1000];
    for &id in ids {
        counts[id] += 1;
    }
    counts
}

pub fn part_1(_input: &str) -> Solution {
    let ids = parse(_input);
    let list = map(&ids);
    list.iter()
        .enumerate()
        .filter(|&a| *a.1 != 0)
        .collect::<Vec<_>>()
        .select_nth_unstable_by(3, |a, b| b.1.cmp(a.1))
        .0
        .iter()
        .map(|&a| a.0)
        .product::<usize>()
        .into()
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
    let list = map(&ids);
    list.iter()
        .enumerate()
        .filter(|&a| *a.1 != 0)
        .collect::<Vec<_>>()
        .select_nth_unstable_by(3, |a, b| a.1.cmp(b.1))
        .0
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
