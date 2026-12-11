use std::time::SystemTime;

use shared::{
    misc::switching_state::SwitchingState,
    parse::{Parsable, ParsableWith},
    range::IRange,
    *,
};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let commands = parse(_input);
    run(2026, &commands).into()
}

fn run(seed: isize, commands: &Vec<Command>) -> isize {
    let mut acc = seed;
    for command in commands {
        acc = apply(acc, command);
    }

    acc
}

fn apply(acc: isize, command: &Command) -> isize {
    if let Some(condition) = command.condition {
        match condition {
            Condition::LessThan(y) => {
                if acc >= y {
                    return acc;
                }
            }
            Condition::GreaterThan(y) => {
                if acc <= y {
                    return acc;
                }
            }
        }
    }

    match command.instruction {
        Instruction::AddTo(x) => x + acc,
        Instruction::SubFrom(x) => x - acc,
    }
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 3545)]
    #[test_case(include_str!("_input.txt"), 7647170)]
    fn example_input(input: &str, expected: isize) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let commands = parse(_input);
    reverse_run(2026, &commands).into()
}

fn reverse_run(result: isize, commands: &Vec<Command>) -> usize {
    let mut state = SwitchingState::new(Vec::new(), Vec::new());
    state.current().push(IRange::new(result, result));

    let mut remaining = commands.len();
    let mut time = SystemTime::now();

    for command in commands.iter().rev() {
        let (current, next) = state.states();
        println!(
            "[{:#15?}] Remaining commands: {:3}, len: {}",
            time.elapsed().unwrap(),
            remaining,
            current.iter().map(|range| range.len()).sum::<usize>()
        );
        time = SystemTime::now();
        remaining -= 1;

        for &after in current.iter() {
            let before = match command.instruction {
                Instruction::AddTo(x) => after - x,
                Instruction::SubFrom(x) => -after + x,
            };

            if let Some(condition) = command.condition {
                match condition {
                    Condition::LessThan(y) => {
                        match after.slice(y) {
                            (_, Some(range)) => next.push(range),
                            _ => (),
                        }
                        match before.slice(y) {
                            (Some(range), _) => next.push(range),
                            _ => (),
                        }
                    }
                    Condition::GreaterThan(y) => {
                        match after.slice(y + 1) {
                            (Some(range), _) => next.push(range),
                            _ => (),
                        }
                        match before.slice(y + 1) {
                            (_, Some(range)) => next.push(range),
                            _ => (),
                        }
                    }
                }
            } else {
                next.push(before);
            }
        }

        current.clear();
        next.sort_unstable();
        let mut merge = next[0];
        for i in 1..next.len() {
            let range = next[i];
            if merge.to + 1 == range.from {
                merge.to = range.to;
            } else {
                current.push(merge);
                merge = range;
            }
        }
        current.push(merge);
        next.clear();
    }

    state.current().iter().map(|range| range.len()).sum()
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 40)]
    #[test_case(include_str!("_input.txt"), 40)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_2(input), expected.into());
    }
}

fn parse(input: &str) -> Vec<Command> {
    let mut vec = Vec::new();
    for line in input.lines() {
        let mut bytes = line.bytes();
        let offset;

        let instruction = match bytes.nth(6).unwrap() {
            b'a' => {
                offset = 7;
                Instruction::AddTo(bytes.next_number().unwrap())
            }
            byte => {
                offset = 13;
                Instruction::SubFrom(bytes.next_number_with(byte).unwrap())
            }
        };

        let condition = if let Some(comparison) = bytes.nth(offset) {
            match comparison {
                b'<' => Some(Condition::LessThan(bytes.next_number().unwrap())),
                b'>' => Some(Condition::GreaterThan(bytes.next_number().unwrap())),
                b => panic!("got {}", b),
            }
        } else {
            Option::None
        };

        vec.push(Command {
            instruction,
            condition,
        });
    }
    vec
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Command {
    instruction: Instruction,
    condition: Option<Condition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    AddTo(isize),
    SubFrom(isize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}
