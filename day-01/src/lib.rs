use shared::{Solution::None, parse::Parsable, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut set = [0usize; 3];
    let mut min = 0;
    let mut counts: Vec<u16> = vec![0; 1000];

    let mut bytes = _input.bytes();
    while let Some(i) = Parsable::<usize>::next_number(&mut bytes) {
        counts[i] += 1;

        if set.contains(&i) {
            min = 0;
            if counts[set[1]] < counts[set[min]] {
                min = 1;
            }
            if counts[set[2]] < counts[set[min]] {
                min = 2;
            }
        } else {
            let count = counts[i];
            if counts[set[min]] < count {
                set[min] = i;
                min = 0;
                if counts[set[1]] < counts[set[min]] {
                    min = 1;
                }
                if counts[set[2]] < counts[set[min]] {
                    min = 2;
                }
            }
        }
    }

    set.iter().product::<usize>().into()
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
    let mut counts: Vec<u16> = vec![0; 1000];

    let mut bytes = _input.bytes();
    while let Some(i) = Parsable::<usize>::next_number(&mut bytes) {
        counts[i] += 1;
    }
    counts
        .iter()
        .enumerate()
        .filter(|&a| *a.1 != 0)
        .collect::<Vec<_>>()
        .select_nth_unstable_by(3, |a, b| a.1.cmp(b.1))
        .0
        .iter()
        .map(|&a| a.0)
        .product::<usize>()
        .into()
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
