/*
    Part one should be doable with a greedy algorithm and some memoization.

    The parsing can be time consuming and it would be faster to hard-code the input data, but
    I like parsing using nom.

    Part 2 was alright, though I struggled with some bugs in my implementation.

    A pleasant day overall.
*/

use std::collections::BTreeSet;

use nom::{
    AsChar, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::{char, space1},
        satisfy,
    },
    combinator::{map, value},
    multi::separated_list0,
    sequence::delimited,
};

use crate::utils::assert_no_data_left;

#[derive(Debug, Clone)]
enum Button {
    AppendsDigit { digit: u8 },
    Multiply { value: u8 },
    Divide { value: u8 },
    ReplaceDigitBase10 { from: u8, to: u8 },
    OctalWeird,
    Backspace,
}

fn replace_digits(previous: i64, from: i64, to: i64) -> i64 {
    assert!(from >= 0 && from < 10);
    assert!(to >= 0 && to < 10);
    // Edge case!!
    if previous == 0 && from == 0 {
        return to;
    }
    let mut result = 0_i64;
    let mut place = 1_i64;
    while place <= previous {
        let digit_in_previous = previous.div_euclid(place) % 10;
        if digit_in_previous == from {
            result += to * place;
        } else {
            result += digit_in_previous * place;
        }
        place *= 10;
    }

    result
}

fn dec_to_oct_int(previous: i64) -> i64 {
    let mut result = 0_i64;
    let mut place = 1_i64;
    let mut n = previous;
    while n > 0 {
        result += (n & 7) * place;
        place *= 10;
        n >>= 3;
    }
    result
}

impl Button {
    fn compute(self: &Self, previous: i64) -> i64 {
        match self {
            Self::AppendsDigit { digit } => previous * 10 + (*digit as i64),
            Self::Multiply { value } => previous * (*value as i64),
            Self::Divide { value } => previous.div_euclid(*value as i64),
            Self::ReplaceDigitBase10 { from, to } => {
                replace_digits(previous, *from as i64, *to as i64)
            }
            Self::OctalWeird => dec_to_oct_int(previous),
            Self::Backspace => previous.div_euclid(10),
        }
    }
}

fn parse_digit(data: &str) -> IResult<&str, u8> {
    map(satisfy(|c| c.is_dec_digit()), |c| c.as_char() as u8 - b'0').parse(data)
}

fn parse_appends_digit(data: &str) -> IResult<&str, Button> {
    map(parse_digit, |digit| Button::AppendsDigit { digit }).parse(data)
}

fn parse_multiply(data: &str) -> IResult<&str, Button> {
    map((char('*'), parse_digit), |(_, digit)| Button::Multiply {
        value: digit,
    })
    .parse(data)
}

fn parse_divide(data: &str) -> IResult<&str, Button> {
    map((char('/'), parse_digit), |(_, digit)| Button::Divide {
        value: digit,
    })
    .parse(data)
}

fn parse_replace_digit_base10(data: &str) -> IResult<&str, Button> {
    map((parse_digit, tag("->"), parse_digit), |(from, _, to)| {
        Button::ReplaceDigitBase10 { from, to }
    })
    .parse(data)
}

fn parse_octal_weird(data: &str) -> IResult<&str, Button> {
    value(Button::OctalWeird, tag("oct")).parse(data)
}

fn parse_backspace(data: &str) -> IResult<&str, Button> {
    value(Button::Backspace, tag("bksp")).parse(data)
}

fn parse_button(data: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            parse_replace_digit_base10,
            parse_appends_digit,
            parse_multiply,
            parse_divide,
            parse_octal_weird,
            parse_backspace,
        )),
        char(']'),
    )
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Button>> {
    separated_list0(space1, parse_button).parse(data)
}

pub fn day_05_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    // Max achievable number, considering 3 button presses
    const MAX_NUMBER: i64 = 999;
    // Max number of numbers, considering 3 button presses
    const MAX_NUMBERS_COUNT: usize = 1000;

    let mut found_numbers: Vec<bool> = vec![false; MAX_NUMBERS_COUNT];
    let mut queue: BTreeSet<(i64, usize)> = BTreeSet::new();

    // No button press
    found_numbers[0] = true;

    // Start
    queue.insert((0, 3));
    queue.insert((0, 2));
    queue.insert((0, 1));

    while let Some((previous_value, button_click_lefts)) = queue.pop_first() {
        assert_ne!(button_click_lefts, 0);
        let next_button_clicks_left = button_click_lefts - 1;
        for button in &data {
            let new_value = button.compute(previous_value);
            assert!(new_value <= MAX_NUMBER);
            found_numbers[new_value as usize] = true;
            if next_button_clicks_left > 0 {
                queue.insert((new_value, next_button_clicks_left));
            }
        }
    }

    found_numbers.iter().enumerate().fold(
        0,
        |acc, (index, found)| if *found { acc + index } else { acc },
    ) as i64
}

pub fn day_05_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    // Max achievable number, considering at most 4 digits
    const MAX_NUMBER: i64 = 9999;
    // Max number of numbers, considering at most 4 digits
    const MAX_NUMBERS_COUNT: usize = 10000;

    let mut found_numbers: Vec<bool> = vec![false; MAX_NUMBERS_COUNT];
    let mut queue: BTreeSet<i64> = BTreeSet::new();

    // No button press, special case for simpler code
    found_numbers[0] = true;

    // The actual max number is not 42 and something that could be computed,
    // but 42 sounds good as an iteration catcher.
    for _nb_pushes in 1..42 {
        let mut found_new_numbers = false;

        for (index, found) in found_numbers.iter().enumerate() {
            if *found {
                queue.insert(index as i64);
            }
        }

        while let Some(previous_value) = queue.pop_first() {
            for button in &data {
                let new_value = button.compute(previous_value);
                if new_value > MAX_NUMBER {
                    continue;
                }
                if !found_numbers[new_value as usize] {
                    found_numbers[new_value as usize] = true;
                    found_new_numbers = true;
                    queue.insert(new_value);
                }
            }
        }

        if !found_new_numbers {
            break;
        }
    }

    found_numbers.iter().enumerate().fold(
        0,
        |acc, (index, found)| if *found { acc + index } else { acc },
    ) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_replace_digits() {
        assert_eq!(replace_digits(101, 1, 8), 808);
        assert_eq!(replace_digits(123456789, 1, 0), 23456789);
        assert_eq!(replace_digits(123456789, 9, 0), 123456780);
        assert_eq!(replace_digits(123456789, 4, 5), 123556789);
        assert_eq!(replace_digits(123456789, 4, 0), 123056789);
        assert_eq!(replace_digits(1, 1, 9), 9);
        assert_eq!(replace_digits(10, 1, 9), 90);
        assert_eq!(replace_digits(100, 1, 9), 900);
        assert_eq!(replace_digits(0, 0, 4), 4);
    }

    #[test]
    fn test_dec_to_oct_int() {
        assert_eq!(dec_to_oct_int(123), 173);
        assert_eq!(dec_to_oct_int(173), 255);
    }

    #[test]
    fn test_backspace() {
        assert_eq!(Button::Backspace.compute(26), 2);
        assert_eq!(Button::Backspace.compute(2), 0);
        assert_eq!(Button::Backspace.compute(0), 0);
    }

    #[test]
    fn test_failures() {
        let mut n = Button::AppendsDigit { digit: 9 }.compute(0);
        assert_eq!(n, 9);
        n = Button::Multiply { value: 9 }.compute(n);
        assert_eq!(n, 81);
        n = Button::Backspace.compute(n);
        assert_eq!(n, 8);
    }

    #[test]
    fn test_day_05_part_1() {
        assert_eq!(day_05_part_1(EXAMPLE), 4268);
    }

    #[test]
    fn test_day_05_part_2() {
        assert_eq!(day_05_part_2(EXAMPLE), 35332647);
    }
}
