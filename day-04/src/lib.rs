use shared::{Solution::None, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut sum = 0;
    for line in _input.lines() {
        let mut bytes = line.bytes().enumerate();

        let mut barcode: Vec<Option<u8>> = Vec::new();
        let mut instructions = Vec::new();

        while let Some((index, byte)) = bytes.next() {
            let parse = match byte {
                b'r' => Some(0),
                b'o' => Some(1),
                b'y' => Some(2),
                b'g' => Some(3),
                b'b' => Some(4),
                b'v' => Some(5),
                _ => Option::None,
            };

            barcode.push(parse);
            if let Some(value) = parse {
                instructions.push((index, value));
            }
        }

        if instructions.len() <= 1 {
            sum += 1;
            continue;
        }

        if let Some(result) = check(instructions.len() - 1, 1, &instructions, &barcode) {
            sum += result;
        } else {
            panic!("unsolvable");
        }
    }
    sum.into()
}

fn check(
    index: usize,
    window_size: usize,
    instructions: &Vec<(usize, u8)>,
    barcode: &Vec<Option<u8>>,
) -> Option<usize> {
    if index == 0 {
        return Some(window_size);
    }

    let current = instructions[index];
    for i in (0..=current.0).rev().step_by(window_size) {
        if let Some(other) = barcode[i] {
            if other != current.1 {
                return Option::None;
            }
        }
    }

    let result = check(index - 1, window_size, instructions, barcode);
    if result.is_some() {
        return result;
    }

    return check(index, window_size + 1, instructions, barcode);
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 16)]
    #[test_case(include_str!("_input.txt"), 7993)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }

    #[test_case("rgbrgbrgbr", 3)]
    #[test_case("?rv", 2)]
    #[test_case("o??v???y", 5)]
    #[test_case("??b?????", 1)]
    #[test_case("???", 1)]
    #[test_case("bbbbbbbb", 1)]
    fn example_line(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    None
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 16)]
    //#[test_case(include_str!("_input.txt"), 16)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
