use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, Write},
    path::Component::CurDir,
    time::SystemTime,
};

use shared::{
    misc::switching_state::SwitchingState,
    parse::{Parsable, ParsableWith},
    *,
};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let commands = parse(_input);
    run(2026, &commands).into()
}

fn run(seed: i64, commands: &Vec<Command>) -> i64 {
    let mut acc = seed;
    for command in commands {
        acc = apply(acc, command);
    }

    acc
}

fn apply(acc: i64, command: &Command) -> i64 {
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
    fn example_input(input: &str, expected: i64) {
        assert_eq!(part_1(input), expected.into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let commands = parse(_input);
    reverse_run(2026, &commands).into()
}

fn reverse_run(result: i64, commands: &Vec<Command>) -> u64 {
    let mut state = SwitchingState::new(
        File::options().read(true).write(true).open("a").unwrap(),
        File::options().read(true).write(true).open("b").unwrap(),
    );

    state.next().set_len(0).unwrap();
    state.current().set_len(0).unwrap();

    let mut writer = BufWriter::new(state.current());
    writer.write_all(&result.to_be_bytes()).unwrap();
    writer.flush().unwrap();
    drop(writer);

    let mut remaining = commands.len();
    let mut time = SystemTime::now();

    for command in commands.iter().rev() {
        let mut count = 0;
        let (current, next) = state.states();

        current.rewind().unwrap();
        next.rewind().unwrap();
        next.set_len(0).unwrap();

        let mut reader = BufReader::new(current);
        let mut writer = BufWriter::new(next);

        let mut buffer = [0u8; 8];
        while reader.read_exact(&mut buffer).is_ok() {
            let after = i64::from_be_bytes(buffer);

            count += 1;

            let before = match command.instruction {
                Instruction::AddTo(x) => after - x,
                Instruction::SubFrom(x) => x - after,
            };

            if let Some(condition) = command.condition {
                match condition {
                    Condition::LessThan(y) => {
                        if after >= y {
                            writer.write_all(&after.to_be_bytes()).unwrap();
                        }

                        if before < y {
                            writer.write_all(&before.to_be_bytes()).unwrap();
                        }
                    }
                    Condition::GreaterThan(y) => {
                        if after <= y {
                            writer.write_all(&after.to_be_bytes()).unwrap();
                        }

                        if before > y {
                            writer.write_all(&before.to_be_bytes()).unwrap();
                        }
                    }
                }
            } else {
                writer.write_all(&before.to_be_bytes()).unwrap();
            }
        }
        writer.flush().unwrap();
        drop(writer);
        drop(reader);

        println!(
            "[{:#15?}] Remaining commands: {:3}, len: {}",
            time.elapsed().unwrap(),
            remaining,
            count
        );
        time = SystemTime::now();
        remaining -= 1;

        state.switch();
    }

    state.current().metadata().unwrap().len() / 8
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 40)]
    #[test_case(include_str!("_input.txt"), 40)]
    fn example_input(input: &str, expected: u64) {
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
    AddTo(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}
