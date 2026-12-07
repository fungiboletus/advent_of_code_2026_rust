/*
    This is a simple exercise but I just want to have clean and verbose code.

    Are an enum and nom necessary? No, but I like it this way.
*/

use nom::{
    IResult, Parser, branch::alt, character::complete::char, combinator::value, multi::many0,
};

use crate::utils::assert_no_data_left;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ColourfulWaypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}
const COLOURS_COUNT: usize = 6;

impl ColourfulWaypoint {
    fn distance_to_other(self: &Self, other: &Self) -> usize {
        let a = *self as usize;
        let b = *other as usize;
        if a < b {
            b - a
        } else {
            COLOURS_COUNT - (a - b)
        }
    }
}

fn parse_colourful_waypoint(data: &str) -> IResult<&str, ColourfulWaypoint> {
    alt((
        value(ColourfulWaypoint::Red, char('r')),
        value(ColourfulWaypoint::Orange, char('o')),
        value(ColourfulWaypoint::Yellow, char('y')),
        value(ColourfulWaypoint::Green, char('g')),
        value(ColourfulWaypoint::Blue, char('b')),
        value(ColourfulWaypoint::Violet, char('v')),
    ))
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<ColourfulWaypoint>> {
    many0(parse_colourful_waypoint).parse(data)
}

fn compute_total_distance(waypoints: &[ColourfulWaypoint]) -> usize {
    let mut sum = 0_usize;
    let mut current_waypoint = ColourfulWaypoint::Red;

    for waypoint in waypoints {
        sum += current_waypoint.distance_to_other(waypoint);
        current_waypoint = *waypoint;
    }

    sum
}

pub fn day_02_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    compute_total_distance(&data) as i64
}

pub fn day_02_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let mut counters: [usize; COLOURS_COUNT] = [0; COLOURS_COUNT];
    for waypoint in data {
        counters[waypoint as usize] += 1;
    }
    let mut current_waypoint = ColourfulWaypoint::Red;
    let mut sum = counters[0] * COLOURS_COUNT;
    if counters[5] > 0 {
        sum += current_waypoint.distance_to_other(&ColourfulWaypoint::Violet)
            + (counters[5] - 1) * COLOURS_COUNT;
        current_waypoint = ColourfulWaypoint::Violet;
    }
    if counters[4] > 0 {
        sum += current_waypoint.distance_to_other(&ColourfulWaypoint::Blue)
            + (counters[4] - 1) * COLOURS_COUNT;
        current_waypoint = ColourfulWaypoint::Blue;
    }
    if counters[3] > 0 {
        sum += current_waypoint.distance_to_other(&ColourfulWaypoint::Green)
            + (counters[3] - 1) * COLOURS_COUNT;
        current_waypoint = ColourfulWaypoint::Green;
    }
    if counters[2] > 0 {
        sum += current_waypoint.distance_to_other(&ColourfulWaypoint::Yellow)
            + (counters[2] - 1) * COLOURS_COUNT;
        current_waypoint = ColourfulWaypoint::Yellow;
    }
    if counters[1] > 0 {
        sum += current_waypoint.distance_to_other(&ColourfulWaypoint::Orange)
            + (counters[1] - 1) * COLOURS_COUNT;
    }

    sum as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_02_part_1() {
        assert_eq!(day_02_part_1("roygbv"), 11);
        assert_eq!(day_02_part_1("vbgyor"), 30);
        assert_eq!(day_02_part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_day_02_part_2() {
        assert_eq!(day_02_part_2("rybryb"), 32);
        assert_eq!(day_02_part_2("vrvbvg"), 33);
        assert_eq!(day_02_part_2("groovyyoyo"), 55);
        assert_eq!(day_02_part_2("roygbvroygbvroygbv"), 103);
    }
}
