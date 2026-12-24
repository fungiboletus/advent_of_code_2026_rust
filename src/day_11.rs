/*
    Part 1 looks straightforward and I expect a hard problem on part 2.

    Part 2: It is about ranges, and probably something one has to do in reverse.
    I may have done a similar puzzle before.

    I hate ranges. Used assistance.
*/

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::i64,
        complete::{line_ending, space0},
    },
    combinator::{map, value},
    multi::separated_list0,
};

use crate::utils::assert_no_data_left;

#[derive(Debug, Clone)]
enum Condition {
    None,
    LessThan { value: i64 },
    GreatherThan { value: i64 },
}

#[derive(Debug, Clone)]
enum Operation {
    Add,
    Substract,
}

#[derive(Debug, Clone)]
struct Instruction {
    value: i64,
    condition: Condition,
    operation: Operation,
}

fn parse_condition(data: &str) -> IResult<&str, Condition> {
    alt((
        map((tag("if acc < "), i64), |(_, value)| Condition::LessThan {
            value,
        }),
        map((tag("if acc > "), i64), |(_, value)| {
            Condition::GreatherThan { value }
        }),
        value(Condition::None, space0),
    ))
    .parse(data)
}

fn parse_instruction(data: &str) -> IResult<&str, Instruction> {
    alt((
        map(
            (tag("acc = acc + "), i64, space0, parse_condition),
            |(_, value, _, condition)| Instruction {
                value,
                operation: Operation::Add,
                condition,
            },
        ),
        map(
            (tag("acc = "), i64, tag(" - acc"), space0, parse_condition),
            |(_, value, _, _, condition)| Instruction {
                value,
                operation: Operation::Substract,
                condition,
            },
        ),
    ))
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Instruction>> {
    separated_list0(line_ending, parse_instruction).parse(data)
}

pub fn day_11_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let mut acc: i64 = 2026;
    for instruction in data {
        let Instruction {
            value,
            condition,
            operation,
        } = instruction;
        match condition {
            Condition::None => {}
            Condition::LessThan { value } => {
                if acc >= value {
                    continue;
                }
            }
            Condition::GreatherThan { value } => {
                if acc <= value {
                    continue;
                }
            }
        }
        match operation {
            Operation::Add => {
                acc += value;
            }
            Operation::Substract => {
                acc = value - acc;
            }
        }
    }
    acc
}

#[derive(Debug)]
struct Interval {
    start: i64,
    stop: i64,
}

impl Interval {
    fn clip(self: &Self, start: i64, stop: i64) -> Option<Interval> {
        let start = self.start.max(start);
        let stop = self.stop.min(stop);
        (start < stop).then_some(Interval { start, stop })
    }

    fn undo(self: &Self, instruction: &Instruction) -> Interval {
        let Instruction {
            value,
            operation,
            condition: _,
        } = instruction;
        match operation {
            Operation::Add => Interval {
                start: self.start - value,
                stop: self.stop - value,
            },
            // Maths are hard
            Operation::Substract => Interval {
                start: value - self.stop + 1,
                stop: value - self.start + 1,
            },
        }
    }
}

pub fn day_11_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    // Bruteforce doesn't work, obviously
    // let mut count = 0;
    // for i in i64::MIN..i64::MAX {
    //     if i % 10000 == 0 {
    //         println!("{i}");
    //     }
    //     if 2026 == run_machine(i, &data) {
    //         count += 1;
    //         println!("{i}");
    //     }
    // }
    // count

    let mut ranges: Vec<Interval> = vec![Interval {
        start: 2026,
        stop: 2027,
    }];
    let mut next: Vec<Interval> = Vec::new();

    for instruction in data.iter().rev() {
        next.clear();

        let (low, high) = match instruction.condition {
            Condition::None => (i64::MIN, i64::MAX),
            Condition::LessThan { value } => (i64::MIN, value),
            Condition::GreatherThan { value } => (value + 1, i64::MAX),
        };

        for iv in &ranges {
            let changed: Interval = iv.undo(instruction);
            next.extend(changed.clip(low, high));
            next.extend(iv.clip(i64::MIN, low));
            next.extend(iv.clip(high, i64::MAX));
        }

        // organise and dedup the ranges
        next.sort_unstable_by_key(|iv| iv.start);
        next.dedup_by(|b, a| {
            if b.start <= a.stop {
                a.stop = a.stop.max(b.stop);
                true
            } else {
                false
            }
        });

        std::mem::swap(&mut ranges, &mut next);
    }

    ranges.iter().map(|iv| iv.stop - iv.start).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_day_11_part_1() {
        assert_eq!(day_11_part_1(EXAMPLE), 3545);
    }

    #[test]
    fn test_day_11_part_2() {
        assert_eq!(day_11_part_2(EXAMPLE), 40);
    }
}
