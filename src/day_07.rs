/*
    I started that delayed, on day 8.
    Part 1 looks straightforward, just a bit time consuming.
    Many people didn't do part 2, so I expect a big twist.

    Looking at the input data, I see that some locations have more than
    one instruction.

    I expect some dead paths on part 2, or worse: a problem that must be solved
    all together using a fancy solver.

    -- Part 2:

    This is indeed worse and must be solved using a fancy solver.
    I tried simpler algorithms with a few rules and opposite rules, without success first.

    The star won't be grabbed for a little while.

    -- Part 2 days later:
    Done it with microlp.
    I struggled and cheated for the equation on the between.
    Also had to switch from integer vars to vars, otherwise
    it was extremely slow.

*/
use std::collections::{HashMap, VecDeque, hash_map::Entry};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_till1},
    character::{
        self,
        complete::{char, line_ending},
    },
    combinator::map,
    multi::separated_list0,
    sequence::separated_pair,
};

use crate::utils::assert_no_data_left;

fn parse_location_name(data: &str) -> IResult<&str, &str> {
    take_till1(|c: char| !matches!(c, 'A'..='Z')).parse(data)
}

type Position = (i64, i64);

#[inline]
fn apply_position_offset(position: &Position, offset: &Position) -> Position {
    let (row, col) = position;
    let (offset_row, offset_col) = offset;
    (row + offset_row, col + offset_col)
}

#[inline]
fn compute_between(a: &Position, b: &Position) -> Position {
    let (row_a, col_a) = a;
    let (row_b, col_b) = b;
    ((row_a + row_b) / 2, (col_a + col_b) / 2)
}

/*#[inline]
fn compute_mirror(a: &Position, b: &Position) -> Position {
    let (row_a, col_a) = a;
    let (row_b, col_b) = b;
    (row_a + row_a - row_b, col_a + col_a - col_b)
}*/

fn parse_position(data: &str) -> IResult<&str, Position> {
    separated_pair(
        character::complete::i64,
        char(','),
        character::complete::i64,
    )
    .parse(data)
}

#[derive(Clone, Copy, Debug)]
enum Location<'a> {
    Exact {
        name: &'a str,
        position: Position,
    },
    From {
        name: &'a str,
        from: &'a str,
        offset: Position,
    },
    Between {
        name: &'a str,
        a: &'a str,
        b: &'a str,
    },
    /*Mirror {
        name: &'a str,
        a: &'a str,
        b: &'a str,
    },*/
}

impl<'a> Location<'a> {
    fn name(&self) -> &'a str {
        match self {
            Location::Exact { name, .. }
            | Location::From { name, .. }
            | Location::Between { name, .. } => name,
            //Location::Mirror { name, .. } => name,
        }
    }
}

/*fn inverse_location_from<'a>(location: &'a Location) -> Location<'a> {
    if let Location::From { name, from, offset } = location {
        let (row, col) = offset;
        let offset = (-row, -col);
        Location::From {
            name: from,
            from: name,
            offset,
        }
    } else {
        panic!("Not a location from");
    }
}*/

/*fn compute_mirrors<'a>(location: &'a Location) -> (Location<'a>, Location<'a>) {
    if let Location::Between { name, a, b } = location {
        (
            Location::Mirror {
                name: a,
                a: name,
                b,
            },
            Location::Mirror {
                name: b,
                a: name,
                b: a,
            },
        )
    } else {
        panic!("Not a location between");
    }
}*/

fn parse_location_exact<'a>(data: &'a str) -> IResult<&'a str, Location<'a>> {
    map(
        (parse_location_name, tag(" is at "), parse_position),
        |(name, _, position)| Location::Exact { name, position },
    )
    .parse(data)
}

fn parse_location_from<'a>(data: &'a str) -> IResult<&'a str, Location<'a>> {
    map(
        (
            parse_location_name,
            tag(" is "),
            parse_position,
            tag(" from "),
            parse_location_name,
        ),
        |(name, _, offset, _, from)| Location::From { name, from, offset },
    )
    .parse(data)
}

fn parse_location_between<'a>(data: &'a str) -> IResult<&'a str, Location<'a>> {
    map(
        (
            parse_location_name,
            tag(" is between "),
            parse_location_name,
            tag(" and "),
            parse_location_name,
        ),
        |(name, _, a, _, b)| Location::Between { name, a, b },
    )
    .parse(data)
}

fn parse_location<'a>(data: &'a str) -> IResult<&'a str, Location<'a>> {
    alt((
        parse_location_exact,
        parse_location_between,
        parse_location_from,
    ))
    .parse(data)
}

fn parse_input_data<'a>(data: &'a str) -> IResult<&'a str, Vec<Location<'a>>> {
    separated_list0(line_ending, parse_location).parse(data)
}

pub fn day_07_part_1(data: &str) -> String {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let mut locations_map: HashMap<&str, &Location> = HashMap::new();
    let mut positions_map: HashMap<&str, Position> = HashMap::new();
    for location in data.iter() {
        /*if locations_map.insert(location.name(), location).is_some() {
            panic!("Part 1 is supposed to be easy!");
        }*/
        locations_map.insert(location.name(), location);
        if let &Location::Exact { name, position } = location {
            positions_map.insert(name, position);
        }
    }

    const SHOVEL_STR: &str = "SHOVEL";

    let mut pile: VecDeque<&str> = VecDeque::new();
    pile.push_front(SHOVEL_STR);
    while let Some(name) = pile.pop_front() {
        let location: &Location = locations_map
            .get(name)
            .expect("No unknown location should be present in the input data");
        if let Some(_position) = positions_map.get(name) {
            continue;
        }
        match location {
            Location::Exact { .. } => continue,
            Location::From { from, offset, .. } => {
                if let Some(position_from) = positions_map.get(from) {
                    let computed_position = apply_position_offset(position_from, offset);
                    positions_map.insert(name, computed_position);
                } else {
                    pile.push_front(from);
                    pile.push_back(name);
                }
            }
            Location::Between { a, b, .. } => {
                if let Some(position_a) = positions_map.get(a) {
                    if let Some(position_b) = positions_map.get(b) {
                        let computed_position = compute_between(position_a, position_b);
                        positions_map.insert(name, computed_position);
                    } else {
                        pile.push_front(b);
                        pile.push_back(name);
                    }
                } else {
                    pile.push_front(a);
                    pile.push_back(name);
                }
            } /*Location::Mirror { .. } => {
                  panic!("No mirrors in part 1 needed");
              }*/
        }
    }

    let position_shovel = positions_map
        .get(SHOVEL_STR)
        .expect("We must have computed the shovel position in part 1");
    let (col, row) = position_shovel;

    format!("{col},{row}")
}

/*fn resolve_or_missing<'a>(
    location: &Location<'a>,
    positions: &HashMap<&'a str, Position>,
) -> Result<Position, Vec<&'a str>> {
    match *location {
        Location::Exact { position, .. } => Ok(position),
        Location::From { from, offset, .. } => {
            if let Some(position_from) = positions.get(from) {
                let computed_position = apply_position_offset(position_from, &offset);
                Ok(computed_position)
            } else {
                Err(vec![from])
            }
        }
        Location::Between { a, b, .. } => match (positions.get(a), positions.get(b)) {
            (Some(position_a), Some(position_b)) => {
                let computed_position = compute_between(position_a, position_b);
                Ok(computed_position)
            }
            (None, Some(_)) => Err(vec![a]),
            (Some(_), None) => Err(vec![b]),
            (None, None) => Err(vec![a, b]),
        },
        Location::Mirror { a, b, .. } => match (positions.get(a), positions.get(b)) {
            (Some(position_a), Some(position_b)) => {
                let computed_position = compute_mirror(position_a, position_b);
                Ok(computed_position)
            }
            (None, Some(_)) => Err(vec![a]),
            (Some(_), None) => Err(vec![b]),
            (None, None) => Err(vec![a, b]),
        },
    }
}*/

pub fn day_07_part_2(data: &str) -> String {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    use microlp::{ComparisonOp, OptimizationDirection, Problem, Variable};
    let mut problem_row = Problem::new(OptimizationDirection::Minimize);
    let mut problem_col = Problem::new(OptimizationDirection::Minimize);
    assert_no_data_left(remaining);

    const MIN_POS: f64 = -32768.0;
    const MAX_POS: f64 = 32768.0;

    let mut variables: HashMap<&str, (Variable, Variable)> = HashMap::new();

    let mut add_variable_if_not_exist = |name| {
        if let Entry::Vacant(entry) = variables.entry(name) {
            let variable_row = problem_row.add_var(0.0, (MIN_POS, MAX_POS));
            let variable_col = problem_col.add_var(0.0, (MIN_POS, MAX_POS));
            entry.insert((variable_row, variable_col));
        }
    };

    for location in data.iter() {
        match location {
            Location::Exact { name, position: _ } => {
                add_variable_if_not_exist(name);
            }
            Location::Between { name, a, b } => {
                add_variable_if_not_exist(name);
                add_variable_if_not_exist(a);
                add_variable_if_not_exist(b);
            }
            Location::From {
                name,
                from,
                offset: _,
            } => {
                add_variable_if_not_exist(name);
                add_variable_if_not_exist(from);
            }
        }
    }

    for location in data.iter() {
        match location {
            Location::Exact { name, position } => {
                let x = variables[name];
                problem_row.add_constraint(&[(x.0, 1.0)], ComparisonOp::Eq, position.0 as f64);
                problem_col.add_constraint(&[(x.1, 1.0)], ComparisonOp::Eq, position.1 as f64);
            }
            Location::Between { name, a, b } => {
                let x = variables[name];
                let a = variables[a];
                let b = variables[b];
                problem_row.add_constraint(
                    &[(a.0, 1.0), (b.0, 1.0), (x.0, -2.0)],
                    ComparisonOp::Eq,
                    0.0,
                );
                problem_col.add_constraint(
                    &[(a.1, 1.0), (b.1, 1.0), (x.1, -2.0)],
                    ComparisonOp::Eq,
                    0.0,
                );
            }
            Location::From { name, from, offset } => {
                let x = variables[name];
                let from = variables[from];
                problem_row.add_constraint(
                    &[(x.0, 1.0), (from.0, -1.0)],
                    ComparisonOp::Eq,
                    offset.0 as f64,
                );
                problem_col.add_constraint(
                    &[(x.1, 1.0), (from.1, -1.0)],
                    ComparisonOp::Eq,
                    offset.1 as f64,
                );
            }
        }
    }
    let result_row = problem_row.solve().expect("unable to solve row problem");
    let result_col = problem_col.solve().expect("unable to solve col problem");
    let solution_row = result_row
        .solution()
        .expect("unable to find a row solution");
    let solution_col = result_col
        .solution()
        .expect("unable to find a col solution");
    let x = variables.get("X").expect("Problem should contain X");
    let value_row = solution_row.var_value(x.0).round();
    let value_col = solution_col.var_value(x.1).round();
    format!("{value_row},{value_col}")

    /*let mut locations_map: HashMap<&str, Vec<Location>> = HashMap::new();
    let mut positions_map: HashMap<&str, Position> = HashMap::new();
    for location in data.iter() {
        locations_map
            .entry(location.name())
            .or_default()
            .push(location.clone());
        /*if let &Location::Exact { name, position } = location {
            positions_map.insert(name, position);
        }*/

        match location {
            Location::Exact { name, position } => {
                positions_map.insert(name, *position);
            }
            Location::From { from, .. } => {
                locations_map
                    .entry(from)
                    .or_default()
                    .push(inverse_location_from(&location));
            }
            Location::Between { .. } => {
                let (mirror_a, mirror_b) = compute_mirrors(location);
                locations_map
                    .entry(mirror_a.name())
                    .or_default()
                    .push(mirror_a);
                locations_map
                    .entry(mirror_b.name())
                    .or_default()
                    .push(mirror_b);
            }
            Location::Mirror { .. } => {
                panic!("Shouldn't expect mirrors yet");
            }
        }
    }

    const X_STR: &str = "X";

    loop {
        for &name in locations_map.keys() {
            println!("{name:?}");
            let unknown: Vec<_> = locations_map
                .keys()
                .filter(|n| !positions_map.contains_key(*n))
                .collect();
            println!("{unknown:?}");
            if let Some(position) = positions_map.get(name) {
                if name == X_STR {
                    let (col, row) = position;
                    return format!("{col},{row}");
                } else {
                    continue;
                }
            }
            if let Some(locations) = locations_map.get(name) {
                for location in locations {
                    match resolve_or_missing(location, &positions_map) {
                        Ok(position) => {
                            positions_map.insert(name, position);
                        }
                        Err(missing) => {
                            let mut w = 1;
                            for missing_name in missing {
                                heap.push(Reverse((weight + w, missing_name)));
                                w += 1;
                            }
                            heap.push(Reverse((weight + w, name)));
                        }
                    }
                }
            }
        }
    }

    panic!("Should have found it by now");*/
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_day_07_part_1() {
        assert_eq!(day_07_part_1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn test_day_07_part_2() {
        let example_with_x = EXAMPLE.replace("SHOVEL", "X");
        assert_eq!(day_07_part_2(&example_with_x), "10185,13797");
    }
}
