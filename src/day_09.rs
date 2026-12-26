/*
    Part 1 looks fine, some work needed.

    Part 2: no ideas, didn't attempt. Came back days later and went straight to the solution thread.

    It's a classic advent of code where the problem data is a specific case as a generic
    solution is very hard. As every time, not a fan. So I will just implement a solution from the
    solution thread and move on. This is the last problem of the year, because the one I liked least.
    Maybe I should keep the good problems to the end.
*/

use ndarray::{Array2, s};
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, line_ending},
    combinator::{map, value},
    multi::{many1, separated_list1},
};
use smallvec::SmallVec;
use std::fmt;

use crate::utils::assert_no_data_left;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
enum Tile {
    #[default]
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::BelowRight => 'F',
            Tile::BelowLeft => '7',
            Tile::AboveRight => 'L',
            Tile::AboveLeft => 'J',
        };
        write!(f, "{c}")
    }
}

impl Tile {
    fn score(self: &Self) -> usize {
        match *self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::AboveRight => 11,
            Tile::AboveLeft => 13,
            _ => 0,
        }
    }
}

fn parse_tile(data: &str) -> IResult<&str, Tile> {
    alt((
        value(Tile::Obstruction, char('#')),
        value(Tile::Damaged, char('.')),
        value(Tile::Vertical, char('|')),
        value(Tile::Horizontal, char('-')),
        value(Tile::BelowRight, char('F')),
        value(Tile::BelowLeft, char('7')),
        value(Tile::AboveRight, char('L')),
        value(Tile::AboveLeft, char('J')),
    ))
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Array2<Tile>> {
    map(separated_list1(line_ending, many1(parse_tile)), |grid| {
        let nb_rows = grid.len();
        let nb_cols = grid.first().map_or(0, |row| row.len());
        Array2::from_shape_fn((nb_rows, nb_cols), |(row, col)| grid[row][col])
    })
    .parse(data)
}

fn pad(grid: &Array2<Tile>) -> Array2<Tile> {
    // create the empty new
    let mut new_array = Array2::from_elem((grid.nrows() + 2, grid.ncols() + 2), Tile::Obstruction);

    // copy the input into the center of the new array
    let mut view = new_array.slice_mut(s![1..1 + grid.nrows(), 1..1 + grid.ncols()]);
    view.assign(grid);
    new_array
}

#[allow(dead_code)]
fn print_grid(grid: &Array2<Tile>) {
    for row in 1..grid.nrows() - 1 {
        for col in 1..grid.ncols() - 1 {
            print!("{}", grid[(row, col)]);
        }
        println!();
    }
}

fn padded_grid_score(grid: &Array2<Tile>) -> usize {
    let mut score: usize = 0;
    for row in 1..grid.nrows() - 1 {
        for col in 1..grid.ncols() - 1 {
            score += (row + (col - 1) * 1000) * grid[(row, col)].score();
        }
    }

    score as usize
}

pub fn day_09_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    // Pad the grid for simplicity
    let mut grid = pad(&data);

    loop {
        let mut changed = false;
        for row in 1..grid.nrows() - 1 {
            for col in 1..grid.ncols() - 1 {
                if grid[(row, col)] != Tile::Damaged {
                    continue;
                }
                let above = matches!(
                    grid[(row - 1, col)],
                    Tile::Vertical | Tile::BelowLeft | Tile::BelowRight
                );
                let below = matches!(
                    grid[(row + 1, col)],
                    Tile::Vertical | Tile::AboveRight | Tile::AboveLeft
                );
                let left = matches!(
                    grid[(row, col - 1)],
                    Tile::Horizontal | Tile::BelowRight | Tile::AboveRight
                );
                let right = matches!(
                    grid[(row, col + 1)],
                    Tile::Horizontal | Tile::BelowLeft | Tile::AboveLeft
                );
                let new_tile = match (above, below, left, right) {
                    (true, true, false, false) => Some(Tile::Vertical),
                    (false, false, true, true) => Some(Tile::Horizontal),
                    (true, false, true, false) => Some(Tile::AboveLeft),
                    (true, false, false, true) => Some(Tile::AboveRight),
                    (false, true, true, false) => Some(Tile::BelowLeft),
                    (false, true, false, true) => Some(Tile::BelowRight),
                    (true, true, true, true)
                    | (true, true, true, false)
                    | (true, true, false, true)
                    | (true, false, true, true)
                    | (false, true, true, true) => {
                        panic!("not supposed to happen!");
                    }
                    // Just wanted to write all cases since we are at it…
                    (false, false, false, false)
                    | (true, false, false, false)
                    | (false, true, false, false)
                    | (false, false, true, false)
                    | (false, false, false, true) => None,
                };

                if let Some(new_tile) = new_tile {
                    grid[(row, col)] = new_tile;
                    changed = true;
                    continue;
                }

                let obstruction_above = matches!(
                    grid[(row - 1, col)],
                    Tile::Obstruction | Tile::Horizontal | Tile::AboveLeft | Tile::AboveRight
                );
                let obstruction_below = matches!(
                    grid[(row + 1, col)],
                    Tile::Obstruction | Tile::Horizontal | Tile::BelowLeft | Tile::BelowRight
                );
                let obstruction_left = matches!(
                    grid[(row, col - 1)],
                    Tile::Obstruction | Tile::Vertical | Tile::BelowLeft | Tile::AboveLeft
                );
                let obstruction_right = matches!(
                    grid[(row, col + 1)],
                    Tile::Obstruction | Tile::Vertical | Tile::BelowRight | Tile::AboveRight
                );

                let new_tile = match (
                    obstruction_above,
                    obstruction_below,
                    obstruction_left,
                    obstruction_right,
                ) {
                    (true, true, false, false) => Some(Tile::Horizontal),
                    (false, false, true, true) => Some(Tile::Vertical),
                    (true, false, true, false) => Some(Tile::BelowRight),
                    (true, false, false, true) => Some(Tile::BelowLeft),
                    (false, true, true, false) => Some(Tile::AboveRight),
                    (false, true, false, true) => Some(Tile::AboveLeft),
                    (true, true, true, true)
                    | (true, true, true, false)
                    | (true, true, false, true)
                    | (true, false, true, true)
                    | (false, true, true, true) => {
                        panic!("not supposed to happen!");
                    }
                    // Just wanted to write all cases since we are at it…
                    (false, false, false, false)
                    | (true, false, false, false)
                    | (false, true, false, false)
                    | (false, false, true, false)
                    | (false, false, false, true) => None,
                };

                if let Some(new_tile) = new_tile {
                    grid[(row, col)] = new_tile;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    //print_grid(&grid);

    padded_grid_score(&grid) as i64
}

fn follow_path(
    neighbors: &Array2<SmallVec<(usize, usize), 4>>,
    start: (usize, usize),
    first: (usize, usize),
) -> (usize, usize) {
    let mut previous = start;
    let mut current = first;

    while neighbors[current].len() == 2 {
        let next = if neighbors[current][0] == previous {
            neighbors[current][1]
        } else {
            neighbors[current][0]
        };
        previous = current;
        current = next;
    }

    return current;
}

pub fn day_09_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let grid = pad(&data);

    let mut neighbors: Array2<SmallVec<(usize, usize), 4>> =
        Array2::from_shape_fn(grid.dim(), |(row, col)| match grid[(row, col)] {
            Tile::Obstruction => SmallVec::from([]),
            Tile::Damaged => SmallVec::from([
                (row - 1, col),
                (row, col - 1),
                (row + 1, col),
                (row, col + 1),
            ]),
            Tile::AboveLeft => SmallVec::from([(row - 1, col), (row, col - 1)]),
            Tile::AboveRight => SmallVec::from([(row - 1, col), (row, col + 1)]),
            Tile::BelowLeft => SmallVec::from([(row + 1, col), (row, col - 1)]),
            Tile::BelowRight => SmallVec::from([(row + 1, col), (row, col + 1)]),
            Tile::Horizontal => SmallVec::from([(row, col - 1), (row, col + 1)]),
            Tile::Vertical => SmallVec::from([(row - 1, col), (row + 1, col)]),
        });

    loop {
        let mut changed = false;
        for row in 1..grid.nrows() - 1 {
            for col in 1..grid.ncols() - 1 {
                let neighbors_for_position = &neighbors[(row, col)];
                // already solved
                if neighbors_for_position.len() == 2 {
                    continue;
                }

                let mut candidates: SmallVec<(usize, usize), 4> = SmallVec::new();
                for neighbor in neighbors_for_position {
                    if neighbors[*neighbor].contains(&(row, col)) {
                        candidates.push(*neighbor);
                    }
                }

                let mut solved: SmallVec<(usize, usize), 4> = SmallVec::new();
                for neighbor in &candidates {
                    if neighbors[*neighbor].len() == 2 {
                        solved.push(*neighbor);
                    }
                }

                if solved.len() == 2 {
                    candidates = solved;
                } else if solved.len() == 1 {
                    let end = follow_path(&neighbors, (row, col), solved[0]);
                    candidates.retain(|candidate| *candidate != end);
                }

                if candidates != neighbors[(row, col)] {
                    neighbors[(row, col)] = candidates;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut final_grid: Array2<Tile> = Array2::default(grid.dim());
    for row in 1..grid.nrows() - 1 {
        for col in 1..grid.ncols() - 1 {
            let neighbors_for_position = &neighbors[(row, col)];
            let neighbors_len = neighbors_for_position.len();
            if neighbors_len == 0 {
                final_grid[(row, col)] = Tile::Obstruction;
                continue;
            } else if neighbors_len != 2 {
                panic!("We haven't solved the problem");
            }
            let above = neighbors_for_position.contains(&(row - 1, col));
            let below = neighbors_for_position.contains(&(row + 1, col));
            let left = neighbors_for_position.contains(&(row, col - 1));
            let right = neighbors_for_position.contains(&(row, col + 1));

            let new_tile = match (above, below, left, right) {
                (true, true, false, false) => Tile::Vertical,
                (false, false, true, true) => Tile::Horizontal,
                (true, false, true, false) => Tile::AboveLeft,
                (true, false, false, true) => Tile::AboveRight,
                (false, true, true, false) => Tile::BelowLeft,
                (false, true, false, true) => Tile::BelowRight,
                _ => panic!("Weird configuration"),
            };

            final_grid[(row, col)] = new_tile;
        }
    }

    padded_grid_score(&final_grid) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_A: &str = "...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_B: &str = "F-7
|#|
L-J";

    const EXAMPLE_C: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn test_day_09_part_1() {
        assert_eq!(day_09_part_1(EXAMPLE_A), 290521);
        assert_eq!(day_09_part_1(EXAMPLE_B), 50104);
        assert_eq!(day_09_part_1(EXAMPLE_C), 1853455);
    }

    #[test]
    fn test_day_09_part_2() {
        assert_eq!(day_09_part_2(EXAMPLE_A), 662985);
        assert_eq!(day_09_part_2(EXAMPLE_B), 50104);
        assert_eq!(day_09_part_2(EXAMPLE_C), 2663193);
    }
}
