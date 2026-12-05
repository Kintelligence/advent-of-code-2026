use shared::{
    misc::switching_state::SwitchingState,
    parse::{ParsableDigit, ToDigit},
    *,
};

use crate::Operation::*;

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let operations = parse(_input);
    let mut map = [false; 1000];
    map[0] = true;
    let mut state = SwitchingState::new(vec![0], Vec::new());

    for _ in 0..3 {
        let (current, next) = state.states();

        for &value in current.iter() {
            for operation in &operations {
                let result = apply(value, operation);
                if !map[result] {
                    map[result] = true;
                    next.push(result);
                }
            }
        }

        current.clear();
        state.switch();
    }

    map.iter()
        .enumerate()
        .filter(|x| *x.1)
        .map(|x| x.0)
        .sum::<usize>()
        .into()
}

fn apply(input: usize, operation: &Operation) -> usize {
    match operation {
        Append(a) => (input * 10) + a,
        Mult(a) => input * a,
        Div(a) => input / a,
        Replace(a, b) => replace(input, *a, *b),
        Octal => octal(input),
        Backspace => input / 10,
    }
}

fn replace(input: usize, a: usize, b: usize) -> usize {
    if input == a {
        return b;
    }
    let mut index = 0;
    let mut result = 0;
    let mut current = input;
    while current != 0 {
        result = result + (if current % 10 == a { b } else { current % 10 }) * 10_usize.pow(index);
        current /= 10;
        index += 1;
    }
    result
}

fn octal(input: usize) -> usize {
    let mut index = 0;
    let mut result = 0;
    let mut current = input;
    while current != 0 {
        result = result + (current % 8) * 10_usize.pow(index);
        current /= 8;
        index += 1;
    }
    result
}

fn parse(input: &str) -> Vec<Operation> {
    let mut vec = Vec::new();
    let mut bytes = input.bytes();

    while let Some(start) = bytes.next() {
        if start != b'[' {
            continue;
        }

        let a = bytes.next().unwrap();
        let b = bytes.next().unwrap();

        vec.push(match (a, b) {
            (_, b']') => Append(a.to_digit().unwrap().into()),
            (b'*', _) => Mult(b.to_digit().unwrap().into()),
            (b'/', _) => Div(b.to_digit().unwrap().into()),
            (_, b'-') => {
                bytes.next();
                Replace(
                    a.to_digit().unwrap().into(),
                    bytes.next_digit().unwrap().into(),
                )
            }
            (b'o', _) => Octal,
            (b'b', _) => Backspace,
            (_, _) => panic!("unknown operation"),
        });
    }
    vec
}

#[derive(Debug)]
enum Operation {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 4268)]
    #[test_case(include_str!("_input.txt"), 22644)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }

    #[test_case("[2]", 0, 2)]
    #[test_case("[*2]", 2, 4)]
    #[test_case("[/4]", 16, 4)]
    #[test_case("[0->5]", 0, 5)]
    #[test_case("[0->5]", 10, 15)]
    #[test_case("[1->5]", 21212, 25252)]
    #[test_case("[oct]", 0, 0)]
    #[test_case("[oct]", 173, 255)]
    #[test_case("[bksp]", 10, 1)]
    #[test_case("[bksp]", 1, 0)]
    fn example_operation(input: &str, value: usize, expected: usize) {
        let operation = &parse(input)[0];
        assert_eq!(apply(value, operation), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let operations = parse(_input);
    let mut map = [false; 10000];
    map[0] = true;
    let mut state = SwitchingState::new(vec![0], Vec::new());
    let mut added = 1;

    while added != 0 {
        added = 0;
        let (current, next) = state.states();

        for &value in current.iter() {
            for operation in &operations {
                let result = apply(value, operation);
                if result < 10000 && !map[result] {
                    map[result] = true;
                    next.push(result);
                    added += 1;
                }
            }
        }

        current.clear();
        state.switch();
    }

    map.iter()
        .enumerate()
        .filter(|x| *x.1)
        .map(|x| x.0)
        .sum::<usize>()
        .into()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 35332647)]
    #[test_case(include_str!("_input.txt"), 39659180)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
