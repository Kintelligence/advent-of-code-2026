use shared::{parse::Parsable, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let (seed, start, lenght) = parse(_input);
    solve(start - 1, lenght, seed).into()
}

fn solve(start: usize, lenght: usize, seed: Vec<char>) -> String {
    let mut string = String::new();

    for i in start..start + lenght {
        let result = solve_index(i, seed.len());
        string.push(seed[result]);
    }

    string
}

fn solve_index(index: usize, len: usize) -> usize {
    let mut i = len - 1;
    let mut n = 0;
    while i < index {
        n += 1;
        i += n;
    }

    let result = n + i - index - 1;
    if result < len {
        return result;
    }

    return solve_index(result, len);
}

fn parse(input: &str) -> (Vec<char>, usize, usize) {
    let mut vec = Vec::new();
    let mut bytes = input.bytes().skip(6);
    while let Some(byte) = bytes.next() {
        if byte.is_ascii_whitespace() {
            break;
        }

        vec.push(byte.into());
    }

    (
        vec,
        bytes.next_number().unwrap(),
        bytes.next_number().unwrap(),
    )
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), "dceacbed")]
    #[test_case(include_str!("_input.txt"), "ktwbdknvwtcdktwb")]
    fn example_input(input: &str, expected: &str) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let (seed, start, lenght) = parse(_input);
    solve(start - 1 + 100000000000000, lenght, seed).into()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), "edebcaac")]
    #[test_case(include_str!("_input.txt"), "dctnvwwtkdctnvdb")]
    fn example_input(input: &str, expected: &str) {
        assert_eq!(part_2(input), expected.into());
    }
}
