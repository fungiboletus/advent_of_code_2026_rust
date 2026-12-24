/*
    Hard problem, but Reddit says it's a simple case: only middle are possible so it can be simplified a lot.

    - It looks like we can pre-compute the mundane entries and exits with classic BFS pathfinding.

    It has been quite challenging puzzle and I won't lie, I used guidance, looking for solutions
    on reddit, and help from agents. While the code is mostly written by me, the algorithm is definitely
    not mine. In the end it's some weird djistra but it has a bit too much weird things.
    For example, the building of rooms with the 6 pairs, depth per depth, I wouldn't have thought of.

*/

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use ndarray::Array2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::{char, line_ending},
        satisfy,
    },
    combinator::{map, value, verify},
    multi::{many1, separated_list1},
    sequence::delimited,
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::utils::assert_no_data_left;

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Array2<char>,
    mundane: Array2<bool>,
}

fn parse_room_name(data: &str) -> IResult<&str, char> {
    satisfy(|c| c.is_alphanumeric()).parse(data)
}

fn parse_recursive(data: &str) -> IResult<&str, Array2<char>> {
    let square_grid = verify(
        separated_list1(line_ending, many1(parse_room_name)),
        |grid: &Vec<Vec<char>>| grid.iter().all(|row| row.len() == grid.len()),
    );

    map(square_grid, |grid| {
        let n = grid.len();
        Array2::from_shape_fn((n, n), |(row, col)| grid[row][col])
    })
    .parse(data)
}

fn parse_mundane(data: &str) -> IResult<&str, Array2<bool>> {
    map(
        separated_list1(
            line_ending,
            many1(alt((value(false, char('#')), value(true, char('.'))))),
        ),
        |grid| {
            let nb_rows = grid.len();
            let nb_cols = grid.first().map_or(0, |row| row.len());
            Array2::from_shape_fn((nb_rows, nb_cols), |(row, col)| grid[row][col])
        },
    )
    .parse(data)
}

fn parse_room(data: &str) -> IResult<&str, Room> {
    map(
        (
            delimited(tag("Room \""), parse_room_name, tag("\":\n\n")),
            parse_recursive,
            tag("\n\n"),
            parse_mundane,
        ),
        |(name, recursive, _, mundane)| Room {
            name: name,
            recursive,
            mundane,
        },
    )
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Room>> {
    separated_list1(tag("\n\n\n"), parse_room).parse(data)
}

#[derive(Debug, Default)]
struct RoomPossibilites {
    vertical: Option<usize>,
    horizontal: Option<usize>,
    top_left: Option<usize>,
    top_right: Option<usize>,
    bottom_left: Option<usize>,
    bottom_right: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum RoomSide {
    Top,
    Right,
    Bottom,
    Left,
}

impl RoomSide {
    fn opposite(self: &Self) -> RoomSide {
        match self {
            RoomSide::Top => RoomSide::Bottom,
            RoomSide::Bottom => RoomSide::Top,
            RoomSide::Left => RoomSide::Right,
            RoomSide::Right => RoomSide::Left,
        }
    }
    fn to_position(self: &Self, size: usize) -> (usize, usize) {
        let middle = size / 2;
        match self {
            RoomSide::Top => (0, middle),
            RoomSide::Bottom => (size - 1, middle),
            RoomSide::Left => (middle, 0),
            RoomSide::Right => (middle, size - 1),
        }
    }
}

impl RoomPossibilites {
    fn get(self: &Self, from: RoomSide, to: RoomSide) -> Option<usize> {
        match (from, to) {
            (RoomSide::Top, RoomSide::Bottom) | (RoomSide::Bottom, RoomSide::Top) => self.vertical,
            (RoomSide::Left, RoomSide::Right) | (RoomSide::Right, RoomSide::Left) => {
                self.horizontal
            }
            (RoomSide::Top, RoomSide::Left) | (RoomSide::Left, RoomSide::Top) => self.top_left,
            (RoomSide::Bottom, RoomSide::Left) | (RoomSide::Left, RoomSide::Bottom) => {
                self.bottom_left
            }
            (RoomSide::Top, RoomSide::Right) | (RoomSide::Right, RoomSide::Top) => self.top_right,
            (RoomSide::Bottom, RoomSide::Right) | (RoomSide::Right, RoomSide::Bottom) => {
                self.bottom_right
            }
            (RoomSide::Top, RoomSide::Top)
            | (RoomSide::Bottom, RoomSide::Bottom)
            | (RoomSide::Left, RoomSide::Left)
            | (RoomSide::Right, RoomSide::Right) => None,
        }
    }
}

fn bfs_flood(mundane: &Array2<bool>, start: (usize, usize)) -> Array2<Option<usize>> {
    let (nb_rows, nb_cols) = mundane.dim();
    let mut visits: Array2<Option<usize>> = Array2::default((nb_rows, nb_cols));

    let mut queue: VecDeque<((usize, usize), usize)> = VecDeque::new();
    const START_COUNT: usize = 1; // The start position counts as one move already
    queue.push_back((start, START_COUNT));

    assert!(mundane[start], "Start position cannot be a wall");

    while let Some(((row, col), moves)) = queue.pop_front() {
        if visits[(row, col)].is_some() {
            continue;
        }
        visits[(row, col)] = Some(moves);
        if row > 0 && mundane[(row - 1, col)] {
            queue.push_back(((row - 1, col), moves + 1));
        }
        if row < nb_rows - 1 && mundane[(row + 1, col)] {
            queue.push_back(((row + 1, col), moves + 1));
        }
        if col > 0 && mundane[(row, col - 1)] {
            queue.push_back(((row, col - 1), moves + 1));
        }
        if col < nb_cols - 1 && mundane[(row, col + 1)] {
            queue.push_back(((row, col + 1), moves + 1));
        }
    }

    visits
}

fn compute_mundane_paths(room: &Room) -> RoomPossibilites {
    let mut possibilites = RoomPossibilites::default();

    let (nb_rows, nb_cols) = room.mundane.dim();
    assert_eq!(nb_rows, nb_cols, "Square check just in case");
    assert!(nb_rows % 2 == 1, "Odd rooms support only");
    let middle = nb_rows / 2;

    let top = (0, middle);
    let bottom = (nb_rows - 1, middle);
    let left = (middle, 0);
    let right = (middle, nb_cols - 1);

    let flood = bfs_flood(&room.mundane, top);
    if let Some(moves_to_bottom) = flood[bottom] {
        possibilites.vertical = Some(moves_to_bottom);
    }
    if let Some(moves_to_left) = flood[left] {
        possibilites.top_left = Some(moves_to_left);
    }
    if let Some(moves_to_right) = flood[right] {
        possibilites.top_right = Some(moves_to_right);
    }

    let flood = bfs_flood(&room.mundane, left);
    if let Some(moves_to_right) = flood[right] {
        possibilites.horizontal = Some(moves_to_right);
    }
    if let Some(moves_to_bottom) = flood[bottom] {
        possibilites.bottom_left = Some(moves_to_bottom);
    }

    let flood = bfs_flood(&room.mundane, right);
    if let Some(moves_to_bottom) = flood[bottom] {
        possibilites.bottom_right = Some(moves_to_bottom);
    }

    possibilites
}

fn shortest_paths(
    room: &Room,
    costs: &FxHashMap<(char, usize), RoomPossibilites>,
    depth: usize,
    from: RoomSide,
) -> [Option<usize>; 4] {
    let mut best: [Option<usize>; 4] = [None; 4];
    let mut visited: FxHashSet<(usize, usize, RoomSide)> = FxHashSet::default();
    // (cost, (row, col), side)
    let mut binary_heap: BinaryHeap<Reverse<(usize, (usize, usize), RoomSide)>> = BinaryHeap::new();

    let size = room.recursive.nrows();
    let from_position = from.to_position(size);
    binary_heap.push(Reverse((0, from_position, from)));

    while let Some(Reverse((cost, (row, col), entry))) = binary_heap.pop() {
        // Already visited
        if !visited.insert((row, col, entry)) {
            continue;
        }

        let name = room.recursive[(row, col)];
        let possibilities = &costs[&(name, depth)];

        for exit in [
            RoomSide::Top,
            RoomSide::Right,
            RoomSide::Bottom,
            RoomSide::Left,
        ] {
            let Some(crossing_cost) = possibilities.get(entry, exit) else {
                continue;
            };
            let new_cost = cost + crossing_cost;

            // If we reached an exit
            if (row, col) == exit.to_position(size) {
                if let Some(previous_best) = &mut best[exit as usize] {
                    best[exit as usize] = Some(new_cost.min(*previous_best));
                } else {
                    best[exit as usize] = Some(new_cost);
                }
                continue;
            }

            // We continue the search
            let next_position = match exit {
                RoomSide::Top if row > 0 => (row - 1, col),
                RoomSide::Bottom if row < size - 1 => (row + 1, col),
                RoomSide::Left if col > 0 => (row, col - 1),
                RoomSide::Right if col < size - 1 => (row, col + 1),
                _ => continue,
            };
            binary_heap.push(Reverse((new_cost, next_position, exit.opposite())));
        }
    }

    best
}

fn compute_part_1(rooms: Vec<Room>, expansions: usize) -> i64 {
    let mut rooms_by_name: [Option<Room>; 256] = [const { None }; 256];
    //let mut mundane_possibilities_by_name: [Option<RoomPossibilites>; 256] = [const { None }; 256];
    let mut costs: FxHashMap<(char, usize), RoomPossibilites> = FxHashMap::default();

    for room in rooms {
        let room_index = room.name as usize;
        costs.insert((room.name, 0), compute_mundane_paths(&room));
        rooms_by_name[room_index] = Some(room);
    }

    for depth in 0..expansions {
        let new_costs: Vec<_> = rooms_by_name
            .par_iter()
            .filter_map(|room| room.as_ref())
            .map(|room| {
                let top = shortest_paths(room, &costs, depth, RoomSide::Top);
                let left = shortest_paths(room, &costs, depth, RoomSide::Left);
                let bottom = shortest_paths(room, &costs, depth, RoomSide::Bottom);

                let possibilities = RoomPossibilites {
                    vertical: top[RoomSide::Bottom as usize],
                    top_left: top[RoomSide::Left as usize],
                    top_right: top[RoomSide::Right as usize],
                    horizontal: left[RoomSide::Right as usize],
                    bottom_left: bottom[RoomSide::Left as usize],
                    bottom_right: bottom[RoomSide::Right as usize],
                };
                ((room.name, depth + 1), possibilities)
            })
            .collect();
        costs.extend(new_costs);
    }

    let room_t = rooms_by_name['T' as usize]
        .as_ref()
        .expect("Should have a room T");

    shortest_paths(room_t, &costs, expansions, RoomSide::Left)[RoomSide::Right as usize]
        .expect("Should find a path") as i64
        - 1
}

fn part_1_with_expansions(data: &str, expansions: usize) -> i64 {
    let (remaining, data) = parse_input_data(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);
    compute_part_1(data, expansions)
}

pub fn day_12_part_1(data: &str) -> i64 {
    part_1_with_expansions(data, 8)
}

pub fn day_12_part_2(_data: &str) -> i64 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn test_day_12_part_1_no_expansions() {
        assert_eq!(part_1_with_expansions(EXAMPLE, 0), 40);
    }

    #[test]
    fn test_day_12_part_1() {
        assert_eq!(day_12_part_1(EXAMPLE), 19472200);
    }

    #[test]
    fn test_day_12_part_2() {
        assert_eq!(day_12_part_2(EXAMPLE), 42);
    }
}
