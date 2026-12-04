use shared::*;

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut sum = 0;
    for line in _input.lines() {
        let barcode = parse(line);
        sum += solve(&barcode);
    }
    sum.into()
}

fn parse(input: &str) -> Vec<Option<u8>> {
    let mut barcode: Vec<Option<u8>> = Vec::new();

    let mut bytes = input.bytes().filter(|a| !a.is_ascii_whitespace());
    while let Some(byte) = bytes.next() {
        barcode.push(match byte {
            b'r' => Some(0),
            b'o' => Some(1),
            b'y' => Some(2),
            b'g' => Some(3),
            b'b' => Some(4),
            b'v' => Some(5),
            _ => Option::None,
        });
    }

    barcode
}

fn solve(barcode: &Vec<Option<u8>>) -> usize {
    if barcode.len() <= 1 {
        return 1;
    }

    let start = barcode.len() - 1;
    let mut window_size = 1;
    loop {
        let mut index = start;
        'index: loop {
            if index == 0 {
                return window_size;
            }

            if let Some(current) = barcode[index] {
                for i in (0..=index).rev().step_by(window_size) {
                    if let Some(other) = barcode[i] {
                        if other != current {
                            break 'index;
                        }
                    }
                }
            }

            index -= 1;
        }

        window_size += 1;
    }
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_1.txt"), 16)]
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
    let barcode = parse(&_input);
    solve(&barcode).into()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_2.txt"), 16)]
    #[test_case(include_str!("_input.txt"), 1709)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
