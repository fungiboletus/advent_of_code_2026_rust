/*
    This one was relatively straightforward and pleasing.

    I didn't try to be fancy, I just use rayon to make it run faster. I think it runs pretty well without being fancy.
*/

use ndarray::Array2;
use nom::{
    IResult, Parser,
    branch::alt,
    character::{complete::char, complete::line_ending},
    combinator::{map, value},
    multi::{many1, separated_list1},
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::utils::assert_no_data_left;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Tree,
    Ground,
}

fn parse_cell(input: &str) -> IResult<&str, Cell> {
    alt((value(Cell::Tree, char('#')), value(Cell::Ground, char('.')))).parse(input)
}

fn parse_input_data(data: &str) -> IResult<&str, Array2<Cell>> {
    map(separated_list1(line_ending, many1(parse_cell)), |grid| {
        let nb_rows = grid.len();
        let nb_cols = grid.first().map_or(0, |row| row.len());
        Array2::from_shape_fn((nb_rows, nb_cols), |(row, col)| grid[row][col])
    })
    .parse(data)
}

pub fn day_03_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let (width, height) = data.dim();
    assert_eq!(width, height, "It should be a square");

    (2..=width)
        .into_par_iter()
        .flat_map_iter(|size| {
            data.windows((size, size))
                .into_iter()
                .map(move |window| (size, window))
        })
        .filter(|(size, window)| {
            let size_m_1 = size - 1;
            window[(0, 0)] == Cell::Tree
                && window[(0, size_m_1)] == Cell::Tree
                && window[(size_m_1, 0)] == Cell::Tree
                && window[(size_m_1, size_m_1)] == Cell::Tree
        })
        .count() as i64
}

pub fn day_03_part_2(data: &str) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let (width, height) = data.dim();
    assert_eq!(width, height, "It should be a square");

    (2..=width)
        .into_par_iter()
        .flat_map_iter(|size| {
            data.windows((size, size))
                .into_iter()
                .map(move |window| (size, window))
        })
        .map(|(size, window)| {
            let size_m_1 = size - 1;
            let mut count = 0_usize;
            // col, row
            for offset in 0..size_m_1 {
                if window[(offset, 0)] == Cell::Tree // top left
                    && window[(size_m_1, offset)] == Cell::Tree // top right
                    && window[(size_m_1-offset, size_m_1)] == Cell::Tree // bottom right
                    && window[(0, size_m_1-offset)] == Cell::Tree
                // bottom left
                {
                    count += 1;
                }
            }
            count
        })
        .sum::<usize>() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_03_part_1() {
        assert_eq!(
            day_03_part_1(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );

        assert_eq!(
            day_03_part_1(
                ".#..#
.....
.....
.#..#
....."
            ),
            1
        );

        assert_eq!(
            day_03_part_1(
                ".....
.....
.##..
.##..
....."
            ),
            1
        );

        assert_eq!(
            day_03_part_1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );

        assert_eq!(
            day_03_part_1(
                "#..#
.##.
.##.
#..#"
            ),
            2
        );

        assert_eq!(
            day_03_part_1(
                "#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );

        assert_eq!(
            day_03_part_1(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );

        assert_eq!(
            day_03_part_1(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );

        assert_eq!(
            day_03_part_1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );

        assert_eq!(
            day_03_part_1(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_day_03_part_2() {
        assert_eq!(
            day_03_part_2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );

        assert_eq!(
            day_03_part_2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );

        assert_eq!(
            day_03_part_2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );

        assert_eq!(
            day_03_part_2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );

        assert_eq!(
            day_03_part_2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );

        assert_eq!(
            day_03_part_2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );

        assert_eq!(
            day_03_part_2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );

        assert_eq!(
            day_03_part_2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
