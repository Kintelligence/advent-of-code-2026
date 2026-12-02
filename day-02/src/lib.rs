use shared::*;

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let mut current = 0;
    let mut distance = 0;

    let mut bytes = _input.bytes();
    while let Some(byte) = bytes.next() {
        let next = match byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!(),
        };

        if current == next {
            distance += 6;
        } else if current < next {
            distance += next - current;
            current = next;
        } else {
            distance += 6 + next - current;
            current = next;
        }
    }

    distance.into()
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_1_11.txt"), 11)]
    #[test_case(include_str!("_test_1_16.txt"), 16)]
    #[test_case(include_str!("_test_1_30.txt"), 30)]
    #[test_case(include_str!("_test_1_35.txt"), 35)]
    #[test_case(include_str!("_input.txt"), 3505)]
    fn example_input(input: &str, expected: i32) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let mut counts = [0; 6];
    let mut bytes = _input.bytes();
    while let Some(byte) = bytes.next() {
        counts[match byte {
            b'o' => 0,
            b'y' => 1,
            b'g' => 2,
            b'b' => 3,
            b'v' => 4,
            b'r' => 5,
            _ => panic!(),
        }] += 1;
    }

    let mut current = 5;
    let mut distance = 6 * counts[5];
    for next in [4, 3, 2, 1, 0] {
        if counts[next] != 0 {
            distance += 6 * (counts[next]) + next - current;
            current = next;
        }
    }
    distance.into()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test_2_32.txt"), 32)]
    #[test_case(include_str!("_test_2_33.txt"), 33)]
    #[test_case(include_str!("_test_2_55.txt"), 55)]
    #[test_case(include_str!("_test_2_103.txt"), 103)]
    #[test_case(include_str!("_input.txt"), 5869)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}
