use shared::{
    Solution::None,
    misc::translator::Translator,
    parse::{Parsable, ParseableUpperId},
    points::ipoint::IPoint,
    *,
};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    let (instructions, mut translator) = parse(_input);
    let mut positions: Vec<Option<IPoint>> = vec![Option::None; instructions.len()];
    let target = translator.translate("SHOVEL".bytes().next_ascii_uppercase_id().unwrap());

    if let Some(position) = find(target, &instructions, &mut positions) {
        return position.into();
    }

    None
}

fn find(
    index: usize,
    instructions: &Vec<Instruction>,
    positions: &mut Vec<Option<IPoint>>,
) -> Option<IPoint> {
    if positions[index].is_some() {
        return positions[index];
    }

    let point = match instructions[index] {
        Instruction::At(point) => Some(point),
        Instruction::From(offset, a) => {
            find(a, instructions, positions).and_then(|point| Some(point + offset))
        }
        Instruction::Between(a, b) => find(a, instructions, positions).and_then(|point_a| {
            find(b, instructions, positions)
                .and_then(|point_b| Some(point_b + (point_a - point_b) / 2))
        }),
        _ => {
            panic!()
        }
    };

    positions[index] = point;
    point
}

fn parse(input: &str) -> (Vec<Instruction>, Translator<usize>) {
    let mut translator = Translator::new();
    let mut instructions = Vec::new();

    for line in input.lines() {
        let mut bytes = line.bytes();
        let id = bytes.next_ascii_uppercase_id().unwrap();
        let index = add_id(id, &mut translator, &mut instructions);

        instructions[index] = match bytes.nth(3).unwrap() {
            b'a' => Instruction::At(IPoint::new(
                bytes.next_number().unwrap(),
                bytes.next_number().unwrap(),
            )),
            b'b' => {
                let a = add_id(
                    bytes.next_ascii_uppercase_id().unwrap(),
                    &mut translator,
                    &mut instructions,
                );
                let b = add_id(
                    bytes.next_ascii_uppercase_id().unwrap(),
                    &mut translator,
                    &mut instructions,
                );

                Instruction::Between(a, b)
            }
            sign => {
                let x: isize = bytes.next_number().unwrap();
                Instruction::From(
                    IPoint::new(
                        x * if sign == b'-' { -1 } else { 1 },
                        bytes.next_number().unwrap(),
                    ),
                    add_id(
                        bytes.next_ascii_uppercase_id().unwrap(),
                        &mut translator,
                        &mut instructions,
                    ),
                )
            }
        };
    }

    (instructions, translator)
}

fn add_id(
    id: usize,
    translator: &mut Translator<usize>,
    instructions: &mut Vec<Instruction>,
) -> usize {
    let index = translator.translate(id);
    if index >= instructions.len() {
        instructions.push(Instruction::None);
    }
    index
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    At(IPoint),
    From(IPoint, usize),
    Between(usize, usize),
    Opposite(usize, usize),
    None,
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 10185,13797)]
    #[test_case(include_str!("_input.txt"), 17193,13857)]
    fn example_input(input: &str, x: isize, y: isize) {
        assert_eq!(part_1(input), IPoint::new(x, y).into());
    }
}

pub fn part_2(_input: &str) -> Solution {
    let (instructions, mut translator) = parse(_input);
    let mut positions: Vec<Option<IPoint>> = vec![Option::None; instructions.len()];
    let target = translator.translate("X".bytes().next_ascii_uppercase_id().unwrap());

    let xinstructions = expand(&instructions);
    let mut todo_list = Vec::new();
    traverse(target, &xinstructions, &mut todo_list);

    println!("{}", target);

    for string in ["WK", "VWH"] {
        let id = translator.translate(string.bytes().next_ascii_uppercase_id().unwrap());
        println!("{} {:?} {:?}", id, xinstructions[id], instructions[id]);
    }

    dbg!(&translator.map);
    dbg!(&instructions);
    dbg!(&xinstructions);

    let mut x = 0;
    while todo_list.len() > 0 {
        x += 1;
        if x > 30 {
            break;
        }

        let mut offset = 0;
        for i in 0..todo_list.len() {
            let index = todo_list[i - offset];
            if locate(index, &xinstructions[index], &mut positions) {
                todo_list.remove(index);
                offset += 1;
            }
        }

        if let Some(position) = positions[target] {
            return position.into();
        }
    }

    None
}

fn locate(
    index: usize,
    instructions: &Vec<Instruction>,
    positions: &mut Vec<Option<IPoint>>,
) -> bool {
    for instruction in instructions {
        if let Some(point) = match instruction {
            Instruction::At(point) => Some(*point),
            Instruction::From(offset, a) => positions[*a].and_then(|p| Some(p + offset)),
            Instruction::Between(a, b) => positions[*a].and_then(|point_a| {
                positions[*b].and_then(|point_b| Some(point_b + (point_a - point_b) / 2))
            }),
            Instruction::Opposite(a, b) => positions[*a].and_then(|point_a| {
                positions[*b].and_then(|point_b| Some(point_a - (point_b - point_a)))
            }),
            _ => {
                panic!()
            }
        } {
            positions[index] = Some(point);
            return true;
        }
    }

    false
}

fn traverse(index: usize, instructions: &Vec<Vec<Instruction>>, todo_list: &mut Vec<usize>) {
    if todo_list.contains(&index) {
        return;
    }

    todo_list.push(index);

    for instruction in instructions[index].iter() {
        match instruction {
            Instruction::From(_, a) => traverse(*a, instructions, todo_list),
            Instruction::Between(a, b) => {
                traverse(*a, instructions, todo_list);
                traverse(*b, instructions, todo_list);
            }
            Instruction::Opposite(a, b) => {
                traverse(*a, instructions, todo_list);
                traverse(*b, instructions, todo_list);
            }
            _ => {}
        }
    }
}

fn expand(instructions: &Vec<Instruction>) -> Vec<Vec<Instruction>> {
    let mut expanded_instructions = Vec::new();
    for &instruction in instructions {
        match instruction {
            Instruction::None => expanded_instructions.push(vec![]),
            _ => expanded_instructions.push(vec![instruction]),
        }
    }

    for (index, &instruction) in instructions.iter().enumerate() {
        match instruction {
            Instruction::From(point, a) => {
                expanded_instructions[a].push(Instruction::From(point * -1, index));
            }
            Instruction::Between(a, b) => {
                expanded_instructions[a].push(Instruction::Opposite(index, b));
                expanded_instructions[b].push(Instruction::Opposite(index, a));
            }
            _ => {}
        }
    }

    expanded_instructions
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_input.txt"), 17193,13857)]
    #[test_case(include_str!("_panda.txt"), 17193,13857)]
    fn example_input(input: &str, x: isize, y: isize) {
        assert_eq!(part_2(input), IPoint::new(x, y).into());
    }

    #[test_case(
        "VWH is between WK and SWCJ
    ",
        "VWH",
        "WK",
        "SWCJ"
    )]
    fn ascii_test(a: &str, b: &str, c: &str, d: &str) {
        let mut bytes = a.bytes();
        assert_eq!(
            bytes.next_ascii_uppercase_id(),
            b.bytes().next_ascii_uppercase_id(),
        );
        bytes.nth(3);
        assert_eq!(
            bytes.next_ascii_uppercase_id(),
            c.bytes().next_ascii_uppercase_id(),
        );
        assert_eq!(
            bytes.next_ascii_uppercase_id(),
            d.bytes().next_ascii_uppercase_id(),
        );
    }
}
