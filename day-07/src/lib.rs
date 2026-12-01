use shared::{Solution::None, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    None
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"))]
    fn example_input(input: &str) {
        assert_eq!(part_1(input), None);
    }

    #[test_case(1)]
    fn real_input(expected: i32) {
        assert_eq!(1, expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    None
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"))]
    fn example_input(input: &str) {
        assert_eq!(part_2(input), None);
    }

    #[test_case(1)]
    fn real_input(expected: i32) {
        assert_eq!(1, expected.into());
    }
}
