/*
    Day 10 part 1: looks like a typical easy path finding exercise.
    I didn't commit and push on the day but I think I did it on day 10.

    Part 2: I didn't attempt as it looked very hard.
    I remember checking the solution thread and indeed the generic problem
    is very hard, perhaps NP-Complete, but the input data is very nice so it should be easily solvable.

    I didn't do it until many days later.

    I tried a greedy approach first, hoping for the best, without much success.
    Then I checked the solution thread and an A* was mentioned.

    Then I played a bit to make it faster. Mostly smallvec and fxhashset.
*/

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use ndarray::Array2;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, line_ending},
    combinator::{map, value},
    multi::{many1, separated_list0, separated_list1},
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use crate::utils::assert_no_data_left;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

fn parse_tile(data: &str) -> IResult<&str, Tile> {
    alt((
        value(Tile::Path, char('.')),
        value(Tile::Crystal, char('#')),
        value(Tile::Robot, char('@')),
        value(Tile::Shelter, char('S')),
    ))
    .parse(data)
}

fn parse_region(data: &str) -> IResult<&str, Array2<Tile>> {
    map(separated_list1(line_ending, many1(parse_tile)), |grid| {
        let nb_rows = grid.len();
        let nb_cols = grid.first().map_or(0, |row| row.len());
        Array2::from_shape_fn((nb_rows, nb_cols), |(row, col)| grid[row][col])
    })
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Array2<Tile>>> {
    separated_list0((line_ending, line_ending), parse_region).parse(data)
}

fn find_robots(region: &Array2<Tile>) -> impl Iterator<Item = (usize, usize)> + '_ {
    region
        .indexed_iter()
        .filter(|(_i, t)| **t == Tile::Robot)
        .map(|(i, _t)| i)
}

fn find_shelters(region: &Array2<Tile>) -> impl Iterator<Item = (usize, usize)> + '_ {
    region
        .indexed_iter()
        .filter(|(_i, t)| **t == Tile::Shelter)
        .map(|(i, _t)| i)
}

fn shortest_path_to_shelter(region: &Array2<Tile>, robot_position: (usize, usize)) -> usize {
    let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
    queue.push_back((robot_position.0, robot_position.1, 0));

    let mut visited: Array2<bool> = Array2::<bool>::default(region.dim());

    while let Some((row, col, moves)) = queue.pop_front() {
        /*if region[(row, col)] == Tile::Crystal {
            continue;
        }*/
        if visited[(row, col)] {
            continue;
        }
        visited[(row, col)] = true;
        if region[(row, col)] == Tile::Shelter {
            return moves;
        }
        // The region has walls all around, conveniently
        if region[(row - 1, col)] != Tile::Crystal {
            queue.push_back((row - 1, col, moves + 1));
        }
        if region[(row + 1, col)] != Tile::Crystal {
            queue.push_back((row + 1, col, moves + 1));
        }
        if region[(row, col - 1)] != Tile::Crystal {
            queue.push_back((row, col - 1, moves + 1));
        }
        if region[(row, col + 1)] != Tile::Crystal {
            queue.push_back((row, col + 1, moves + 1));
        }
    }

    panic!("Didn't find a shelter");
}

//fn all_robots_in_shelters(robots: &[(usize, usize)], distance_grid: &Array2<usize>) -> bool {
fn all_robots_in_shelters(robots: &[u16], distance_grid: &Array2<usize>) -> bool {
    robots
        .iter()
        .all(|robot| distance_grid[decode_position(*robot)] == 0)
}

//fn cost_heuristic(steps: usize, robots: &[(usize, usize)], distance_grid: &Array2<usize>) -> usize {
fn cost_heuristic(steps: usize, robots: &[u16], distance_grid: &Array2<usize>) -> usize {
    robots
        .iter()
        .map(|robot| distance_grid[decode_position(*robot)])
        .max()
        .unwrap_or(0)
        + steps
}

#[inline]
fn encode_position(row: usize, col: usize) -> u16 {
    ((row << 8) | col) as u16
}

#[inline]
fn decode_position(position: u16) -> (usize, usize) {
    ((position >> 8) as usize, (position & 0xFF) as usize)
}

fn solve_region_part_2(region: &Array2<Tile>) -> usize {
    let distance_grid = compute_distance_grid_to_nearest_shelter(region);
    //type RobotPosition = (usize, usize);
    type RobotPosition = u16;
    //type RobotPositions = Vec<RobotPosition>;
    type RobotPositions = SmallVec<RobotPosition, 5>;

    let mut binary_heap: BinaryHeap<Reverse<(usize, usize, RobotPositions)>> = BinaryHeap::new();
    let robots_at_start: RobotPositions = find_robots(region)
        .map(|(row, col)| encode_position(row, col))
        .collect();
    binary_heap.push(Reverse((
        cost_heuristic(0, &robots_at_start, &distance_grid),
        0,
        robots_at_start,
    )));

    //let mut visited: BTreeSet<RobotPositions> = BTreeSet::new();
    //let mut visited: HashSet<RobotPositions> = HashSet::new();
    let mut visited: FxHashSet<RobotPositions> = FxHashSet::default();

    while let Some(Reverse((_cost, steps, robots_state))) = binary_heap.pop() {
        if all_robots_in_shelters(&robots_state, &distance_grid) {
            return steps;
        }
        if visited.contains(&robots_state) {
            continue;
        }
        visited.insert(robots_state.clone());
        for (direction_row, direction_col) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let new_robots_state: RobotPositions = robots_state
                .iter()
                .map(|position| -> u16 {
                    let (row, col) = decode_position(*position);
                    let new_row = row.wrapping_add_signed(direction_row);
                    let new_col = col.wrapping_add_signed(direction_col);
                    if region[(new_row, new_col)] != Tile::Crystal {
                        encode_position(new_row, new_col)
                    } else {
                        encode_position(row, col)
                    }
                })
                .collect();
            if !visited.contains(&new_robots_state) {
                binary_heap.push(Reverse((
                    cost_heuristic(steps + 1, &new_robots_state, &distance_grid),
                    steps + 1,
                    new_robots_state,
                )));
            }
        }
    }

    panic!("Should have finished");
}

fn compute_distance_grid_to_nearest_shelter(region: &Array2<Tile>) -> Array2<usize> {
    let mut distance_grid: Array2<usize> = Array2::from_elem(region.dim(), usize::MAX);

    let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
    for (shelter_row, shelter_col) in find_shelters(region) {
        queue.push_back((shelter_row, shelter_col, 0));
    }

    while let Some((row, col, moves)) = queue.pop_front() {
        if distance_grid[(row, col)] < usize::MAX {
            continue;
        }
        distance_grid[(row, col)] = moves;
        if region[(row - 1, col)] != Tile::Crystal {
            queue.push_back((row - 1, col, moves + 1));
        }
        if region[(row + 1, col)] != Tile::Crystal {
            queue.push_back((row + 1, col, moves + 1));
        }
        if region[(row, col - 1)] != Tile::Crystal {
            queue.push_back((row, col - 1, moves + 1));
        }
        if region[(row, col + 1)] != Tile::Crystal {
            queue.push_back((row, col + 1, moves + 1));
        }
    }

    distance_grid
}

fn shortest_paths_for_all_robots(region: &Array2<Tile>) -> usize {
    find_robots(region)
        .map(|robot_position| shortest_path_to_shelter(region, robot_position))
        .sum()
}

pub fn day_10_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    data.par_iter()
        .map(shortest_paths_for_all_robots)
        .product::<usize>() as i64
}

pub fn day_10_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    data.par_iter().map(solve_region_part_2).product::<usize>() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_day_10_part_1() {
        assert_eq!(day_10_part_1(EXAMPLE), 48384);
    }

    #[test]
    fn test_day_10_part_2() {
        assert_eq!(day_10_part_2(EXAMPLE), 21 * 16 * 34);
    }
}
