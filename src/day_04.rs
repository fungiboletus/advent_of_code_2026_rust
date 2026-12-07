/*
    I will admit that day 4 was a lot more complex than I thought.

    I could only thing of very stupid greedy algorithms, which would work given the small input size (<= 8),
    but I wanted to find something better. The end of the day happened
    and I didn't implement anything so I asked AI to guide me towards a good solution.

    I got guided out of my comfort zone with FFT shit, and I am now reflecting about my life.
    I should have done a stupid greedy algorithm myself or look for advises on reddit.

    I have done a simple AI suggested good enough version that I can understand. Overall I think
    this kind of day requires to know the good algorithm in advance. I did not.

    Part 2 shows that a stupid greedy algorithm wouldn't have made it.
*/

use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, line_ending},
    combinator::value,
    multi::{many1, separated_list0},
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::utils::assert_no_data_left;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Wildcard = 255,
}

fn parse_colour(data: &str) -> IResult<&str, Colour> {
    alt((
        value(Colour::Red, char('r')),
        value(Colour::Orange, char('o')),
        value(Colour::Yellow, char('y')),
        value(Colour::Green, char('g')),
        value(Colour::Blue, char('b')),
        value(Colour::Violet, char('v')),
        value(Colour::Wildcard, char('?')),
    ))
    .parse(data)
}

fn parse_barcode(data: &str) -> IResult<&str, Vec<Colour>> {
    many1(parse_colour).parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Vec<Colour>>> {
    separated_list0(line_ending, parse_barcode).parse(data)
}

#[inline]
fn colour_match(a: Colour, b: Colour) -> bool {
    a == b || a == Colour::Wildcard || b == Colour::Wildcard
}

#[inline]
fn period_match(barcode: &[Colour], period: usize) -> bool {
    let length = barcode.len();

    for i in 0..length {
        for j in ((i + period)..length).step_by(period) {
            if !colour_match(barcode[i], barcode[j]) {
                return false;
            }
        }
    }

    true
}

fn smallest_period(barcode: &[Colour]) -> usize {
    let length = barcode.len();
    for period in 1..=length {
        if period_match(barcode, period) {
            return period;
        }
    }
    unreachable!("We must find a valid period");
}

pub fn day_04_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    data.par_iter()
        .map(|barcode| smallest_period(barcode))
        .sum::<usize>() as i64
}

pub fn day_04_part_2(data: &str) -> i64 {
    let no_lines_data = data.replace("\n", "");
    day_04_part_1(&no_lines_data)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_day_04_part_1() {
        println!("yoa");
        assert_eq!(day_04_part_1("rgbrgbrgbr"), 3);
        println!("yob");
        assert_eq!(day_04_part_1("?rv"), 2);
        assert_eq!(day_04_part_1("o??v???y"), 5);
        assert_eq!(day_04_part_1("??bg?v??"), 4);
        assert_eq!(day_04_part_1("??b?????"), 1);
        assert_eq!(day_04_part_1("???"), 1);
        assert_eq!(day_04_part_1(EXAMPLE), 16);
    }

    #[test]
    fn test_day_04_part_2() {
        assert_eq!(
            day_04_part_2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16
        );
    }
}
