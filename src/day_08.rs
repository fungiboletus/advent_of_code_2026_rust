/*
    Looks like a classic problem, involving some maths.

    Building the string in part 1 would work but I expect part 2 to be
    much more difficult, so I rather do it correctly from the start.

    I didn't remember the formulas, so I had to find them. I'm not the best
    at finding out those kinds of formulas.

    I solved the part 1 in excel first, on a small example.

    Implementation was pretty straightforward, except a one off error that
    was easy to spot and that I fixed without trying to understand why.

    Part 2 worked immediately.
*/

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{alphanumeric1, line_ending, usize},
    combinator::map,
    sequence::preceded,
};

use crate::utils::assert_no_data_left;

struct Day8Data {
    seed: Vec<char>,
    password_start: usize,
    password_length: usize,
}

fn parse_seed(data: &str) -> IResult<&str, Vec<char>> {
    preceded(
        tag("Seed: "),
        map(alphanumeric1, |s: &str| s.chars().collect()),
    )
    .parse(data)
}

fn parse_password_start(data: &str) -> IResult<&str, usize> {
    preceded(tag("Password start: "), usize).parse(data)
}

fn parse_password_length(data: &str) -> IResult<&str, usize> {
    preceded(tag("Password length: "), usize).parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Day8Data> {
    map(
        (
            parse_seed,
            line_ending,
            parse_password_start,
            line_ending,
            parse_password_length,
        ),
        |(seed, _, password_start, _, password_length)| Day8Data {
            seed,
            password_start,
            password_length,
        },
    )
    .parse(data)
}

fn solve_day_08(data: &str, bump: usize) -> String {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let Day8Data {
        seed,
        password_start,
        password_length,
    } = data;

    let password_start = password_start + bump;

    let seed_length = seed.len();

    let mut password: Vec<char> = Vec::with_capacity(password_length);

    for final_index in password_start - 1..password_start + password_length - 1 {
        let mut index = final_index;
        loop {
            if index < seed_length {
                password.push(seed[index]);
                break;
            }
            let generation = ((8 * (index - seed_length) + 1).isqrt() - 1) / 2 + 1;
            let position_in_new = index - seed_length - generation * (generation - 1) / 2;
            let position_general = 2 * generation - 2 - position_in_new;
            index = position_general;
        }
    }

    String::from_iter(password)
}

pub fn day_08_part_1(data: &str) -> String {
    solve_day_08(data, 0)
}
pub fn day_08_part_2(data: &str) -> String {
    solve_day_08(data, 100000000000000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_SIMPLE: &str = "Seed: abc
Password start: 15
Password length: 4";

    const EXAMPLE_NORMAL: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_day_08_part_1() {
        assert_eq!(day_08_part_1(EXAMPLE_SIMPLE), "acbc");
        assert_eq!(day_08_part_1(EXAMPLE_NORMAL), "dceacbed");
    }

    #[test]
    fn test_day_08_part_2() {
        assert_eq!(day_08_part_2(EXAMPLE_NORMAL), "edebcaac");
    }
}
