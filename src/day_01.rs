use nom::{IResult, Parser, character::complete::line_ending, multi::separated_list0};

use crate::utils::assert_no_data_left;

fn parse_input_data(data: &str) -> IResult<&str, Vec<usize>> {
    separated_list0(line_ending, nom::character::complete::usize).parse(data)
}

// Not the most elegant, but I wanted to have it in O(n)
pub fn day_01_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    const MAX_NUMBER: usize = 1000;
    let mut counters: [usize; MAX_NUMBER] = [0; MAX_NUMBER];

    for number in data {
        assert!(number < MAX_NUMBER, "Insupported number: too high");
        counters[number] += 1;
    }

    let mut max_a = 0_usize;
    let mut max_b = 0_usize;
    let mut max_c = 0_usize;
    let mut number_max_a = 0_usize;
    let mut number_max_b = 0_usize;
    let mut number_max_c = 0_usize;

    for number in 0..MAX_NUMBER {
        let counter = counters[number];
        if counter > max_a {
            max_c = max_b;
            max_b = max_a;
            max_a = counter;
            number_max_c = number_max_b;
            number_max_b = number_max_a;
            number_max_a = number;
        } else if counter > max_b {
            max_c = max_b;
            max_b = counter;
            number_max_c = number_max_b;
            number_max_b = number;
        } else if counter > max_c {
            max_c = counter;
            number_max_c = number;
        }
    }

    (number_max_a * number_max_b * number_max_c) as i64
}

pub fn day_01_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    const MAX_NUMBER: usize = 1000;
    let mut counters: [usize; MAX_NUMBER] = [0; MAX_NUMBER];

    for number in data {
        assert!(number < MAX_NUMBER, "Insupported number: too high");
        counters[number] += 1;
    }

    let mut min_a = MAX_NUMBER;
    let mut min_b = MAX_NUMBER;
    let mut min_c = MAX_NUMBER;
    let mut number_min_a = 0_usize;
    let mut number_min_b = 0_usize;
    let mut number_min_c = 0_usize;

    for number in 0..MAX_NUMBER {
        let counter = counters[number];
        if counter == 0 {
            continue;
        }
        if counter < min_a {
            min_c = min_b;
            min_b = min_a;
            min_a = counter;
            number_min_c = number_min_b;
            number_min_b = number_min_a;
            number_min_a = number;
        } else if counter < min_b {
            min_c = min_b;
            min_b = counter;
            number_min_c = number_min_b;
            number_min_b = number;
        } else if counter < min_c {
            min_c = counter;
            number_min_c = number;
        }
    }

    (number_min_a * number_min_b * number_min_c) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_day_01_part_1() {
        assert_eq!(day_01_part_1(EXAMPLE), 186276);
    }

    #[test]
    fn test_day_01_part_2() {
        assert_eq!(day_01_part_2(EXAMPLE), 193050);
    }
}
