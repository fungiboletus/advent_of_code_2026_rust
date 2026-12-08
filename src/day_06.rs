/*
    Day 6 sounds like an interesting problem that I didn't encounter before.

    Tentative 1:
    To me, it sounds like a layout algorithm, in which one doesn't have to find the optimal
    layout but perhaps a layout where no lines are crossing.

    I am not so aware of classic algorithms in this field, but my naive tentative would be to
    use the physical springy layout of meshes, where the layout slowly adjusts itself until it
    stabilises, somewhat. Sometimes it can also jumps off screen.

    It's perhaps not the best kind of algorithm for the problem, but I think it may run in O(n),
    the number of lights and a few iterations, and give the appropriate results for part 1.

    Results of tentative 1:
    It didn't give the right answer most of the time. The approach didn't work. Even with some
    majority voting.
    Moreover, this wasn't as simple as I thought to implement it correctly and I had to spend
    time fixing some sign errors and finding strategies to stabilise the algorithm.

    The current version isn't ideal, it doesn't find good layouts as apparently nodes must
    push each others out, and it needs to cool down better, but this is not the correct solution.
    It's still there commented out for posterity.

    Tentative 2:
    I have to admit that after this, I went to reddit to the solution thread and asked an LLM
    to tell me the trick without spoiling too much. I don't think I would have found the trick
    by myself.

    I am still struggling as much as before working with grids, but I managed somewhat,
    though I have to admit that I did most of the debugging using modern tools because
    I don't really enjoy debugging when it's past bed time.

    Overall, it has been a good day with a lot of ugly code but it runs okay
    and I feel ownership and accomplishment, though I had to get the hint about
    how to destroy the grids from the corners in part 1, and I guessed part 2.
*/

use std::collections::{BTreeSet, HashSet};

use nom::{
    IResult, Parser,
    character::complete::{char, line_ending, usize},
    combinator::verify,
    multi::{separated_list0, separated_list1},
    sequence::separated_pair,
};

use crate::utils::assert_no_data_left;

//const MAX_ID: usize = 10;
const MAX_ID: usize = 10_000;
fn parse_light_id(data: &str) -> IResult<&str, usize> {
    verify(usize, |id| *id < MAX_ID).parse(data)
}

fn parse_connections(data: &str) -> IResult<&str, Vec<usize>> {
    separated_list1(char(','), parse_light_id).parse(data)
}

fn parse_instructions_line(data: &str) -> IResult<&str, (usize, Vec<usize>)> {
    separated_pair(parse_light_id, char('-'), parse_connections).parse(data)
}

fn parse_instructions(data: &str) -> IResult<&str, Vec<(usize, Vec<usize>)>> {
    separated_list0(line_ending, parse_instructions_line).parse(data)
}

/*#[inline]
fn compute_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (a_x, a_y) = a;
    let (b_x, b_y) = b;
    let diff_x = a_x - b_x;
    let diff_y = a_y - b_y;
    // The distance square might be good enough actually
    // (diff_x * diff_x + diff_y * diff_y)
    (diff_x * diff_x + diff_y * diff_y).sqrt()
}

// Given two points, compute the movement between the two points.
fn compute_movement_step(a: (f64, f64), b: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    const REST: f64 = 1.0; // ideal resting distance
    const K: f64 = 0.5;
    const MAX_MOVE: f64 = 0.5;
    const MIN_DISTANCE: f64 = 0.0000001;

    let (a_x, a_y) = a;
    let (b_x, b_y) = b;
    let diff_x = a_x - b_x;
    let diff_y = a_y - b_y;

    // MIN_DISTANCE is a hack to avoid divide by zero
    let distance = compute_distance(a, b).max(MIN_DISTANCE);

    let unit_x = diff_x / distance;
    let unit_y = diff_y / distance;

    let stretch = distance - REST;
    // Stronger effect
    //let stretch = stretch * stretch.abs();

    // Limit the effect of the movement
    let movement = (stretch * K / 2.0).clamp(-MAX_MOVE, MAX_MOVE);

    let movement_x = unit_x * movement;
    let movement_y = unit_y * movement;

    let new_a_x = a_x - movement_x;
    let new_a_y = a_y - movement_y;
    let new_b_x = b_x + movement_x;
    let new_b_y = b_y + movement_y;

    ((new_a_x, new_a_y), (new_b_x, new_b_y))
}

pub fn day_06_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_instructions(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let mut coordinates: [(f64, f64); MAX_ID] = [(0.0, 0.0); MAX_ID];

    // Actually, it seems that all IDs are there from 1 to max_ids, except the last one that is
    // 2026
    let all_ids: Vec<usize> = data
        .iter()
        // Mine
        /*.flat_map(|instruction_line| {
            let (from_id, b_ids) = instruction_line;
            let mut ids = to_ids.clone();
            ids.push(*from_id);
            ids
        })*/
        // Not mine
        .flat_map(|(from_id, to_ids)| to_ids.iter().copied().chain(std::iter::once(*from_id)))
        //.collect::<HashSet<usize>>() // unsorted
        .collect::<BTreeSet<usize>>() // neatly sorted
        .into_iter()
        .collect();

    let nb_ids = all_ids.len();

    let all_connections: Vec<(usize, usize)> = data
        .iter()
        .flat_map(|(from_id, to_ids)| {
            to_ids
                .iter()
                .map(|to_id| (*from_id.min(to_id), *from_id.max(to_id)))
        })
        .collect::<BTreeSet<(usize, usize)>>()
        .into_iter()
        .collect();

    //println!("{all_ids:?}");
    //println!("{all_connections:?}");
    //println!("len: {:?}", all_ids.len());

    // Initialise everything with random coordinates
    for id in &all_ids {
        let random_x: f64 = rand::random::<f64>() * nb_ids as f64;
        let random_y: f64 = rand::random::<f64>() * nb_ids as f64;
        coordinates[*id] = (random_x, random_y);
    }

    //println!("{coordinates:?}");

    for _ in 0..42000 {
        for connection in &all_connections {
            let (id_a, id_b) = *connection;
            let coordinates_a = coordinates[id_a];
            let coordinates_b = coordinates[id_b];

            let (new_coordinates_a, new_coordinates_b) =
                compute_movement_step(coordinates_a, coordinates_b);

            coordinates[id_a] = new_coordinates_a;
            coordinates[id_b] = new_coordinates_b;
        }
        //println!("{coordinates:?}");
    }

    // find the middle by average
    let (sum_x, sum_y) = all_ids
        .iter()
        .fold((0.0_f64, 0.0_f64), |(acc_x, acc_y), id| {
            let (x, y) = coordinates[*id];
            (acc_x + x, acc_y + y)
        });

    let middle_x = sum_x / (nb_ids as f64);
    let middle_y = sum_y / (nb_ids as f64);
    let middle = (middle_x, middle_y);
    println!("middle: {middle_x:?} {middle_y:?}");
    // find the nearest to the middle
    let nearest_id = all_ids.iter().min_by(|id_a, id_b| {
        let a = coordinates[**id_a];
        let b = coordinates[**id_b];
        compute_distance(a, middle).total_cmp(&compute_distance(b, middle))
    });
    println!("nearest id: {nearest_id:?}");

    nearest_id as i64
}*/

struct BuildDataResult {
    all_ids: Vec<usize>,
    connections_map: [Vec<usize>; MAX_ID],
}

fn build_data(data: &Vec<(usize, Vec<usize>)>) -> BuildDataResult {
    let mut connections_map: [Vec<usize>; MAX_ID] = [const { Vec::new() }; MAX_ID];

    // Actually, it seems that all IDs are there from 1 to max_ids, except the last one that is
    // 2026
    let all_ids: Vec<usize> = data
        .iter()
        // Mine
        /*.flat_map(|instruction_line| {
            let (from_id, b_ids) = instruction_line;
            let mut ids = to_ids.clone();
            ids.push(*from_id);
            ids
        })*/
        // Not mine
        .flat_map(|(from_id, to_ids)| to_ids.iter().copied().chain(std::iter::once(*from_id)))
        //.collect::<HashSet<usize>>() // unsorted
        .collect::<BTreeSet<usize>>() // neatly sorted
        .into_iter()
        .collect();
    let nb_ids = all_ids.len();
    let square_size = nb_ids.isqrt();
    assert_eq!(nb_ids, square_size * square_size, "This is not a square");

    let all_connections: Vec<(usize, usize)> = data
        .iter()
        .flat_map(|(from_id, to_ids)| {
            to_ids
                .iter()
                .map(|to_id| (*from_id.min(to_id), *from_id.max(to_id)))
        })
        .collect::<BTreeSet<(usize, usize)>>()
        .into_iter()
        .collect();

    for connection in &all_connections {
        let (id_a, id_b) = *connection;
        connections_map[id_a].push(id_b);
        connections_map[id_b].push(id_a);
    }

    BuildDataResult {
        all_ids,
        connections_map,
    }
}

pub fn day_06_part_1(data: &str) -> i64 {
    let (remaining, data) = parse_instructions(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let BuildDataResult {
        mut all_ids,
        mut connections_map,
    } = build_data(&data);

    loop {
        let nb_ids = all_ids.len();
        if nb_ids == 1 {
            return all_ids[0] as i64;
        }
        let square_size = nb_ids.isqrt();
        assert_eq!(nb_ids, square_size * square_size, "This is not a square");
        let nb_sides = 4 * (square_size - 2);

        let mut removed_corners_count = 0_usize;
        let mut removed_sides_count = 0_usize;
        let mut to_remove: HashSet<usize> = HashSet::new();
        for id in &all_ids {
            let nb_connections = connections_map[*id].len();
            if nb_connections == 2 {
                removed_corners_count += 1;
                to_remove.insert(*id);
            } else if nb_connections == 3 {
                removed_sides_count += 1;
                to_remove.insert(*id);
            } else if nb_connections != 4 {
                panic!("Should not happen: {nb_connections:?}");
            }
        }
        assert_eq!(removed_corners_count, 4);
        assert_eq!(removed_sides_count, nb_sides);

        all_ids.retain(|id| !to_remove.contains(id));
        for connections in connections_map.iter_mut() {
            connections.retain(|id| !to_remove.contains(id));
        }
    }
}

fn top_most_left_connection(
    untouched_connections_map: &[Vec<usize>; MAX_ID],
    coordinates: &[(usize, usize); MAX_ID],
    id: usize,
) -> (usize, usize) {
    untouched_connections_map[id]
        .iter()
        .map(|&n| coordinates[n])
        .min()
        .unwrap_or((usize::MAX, usize::MAX))
}

fn find_next_side(
    connections_map: &[Vec<usize>; MAX_ID],
    untouched_connections_map: &[Vec<usize>; MAX_ID],
    coordinates: &[(usize, usize); MAX_ID],
    previous: usize,
    current: usize,
) -> (usize, bool) {
    let connections = &connections_map[current];
    let next = connections
        .iter()
        /*.find(|&id| {
            let len = connections_map[*id].len();
            (len == 2 || len == 3) && *id != previous
        })*/
        .filter(|&id| {
            let len = connections_map[*id].len();
            (len == 2 || len == 3) && *id != previous
        })
        .min_by_key(|&id| top_most_left_connection(&untouched_connections_map, coordinates, *id))
        .expect("We must find a next side");
    (*next, connections_map[*next].len() == 2)
}

pub fn day_06_part_2(data: &str) -> String {
    let (remaining, data) = parse_instructions(data).expect("Failed to parse input data");
    assert_no_data_left(remaining);

    let BuildDataResult {
        mut all_ids,
        mut connections_map,
    } = build_data(&data);

    let nb_ids = all_ids.len();
    assert!(nb_ids >= 4);

    let untouched_connections_map = connections_map.clone();
    // col, row
    let mut coordinates: [(usize, usize); MAX_ID] = [(usize::MAX, usize::MAX); MAX_ID];

    let mut row = 0_usize;
    let mut col = 0_usize;

    // right, down, left, up
    const DIRECTIONS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    loop {
        // find the first connection with 2 other connections, a corner
        //let Some(&top_left_corner) = all_ids.iter().find(|&id| connections_map[*id].len() == 2)
        let Some(&top_left_corner) = all_ids
            .iter()
            .filter(|&id| connections_map[*id].len() == 2)
            .min_by_key(|&id| {
                top_most_left_connection(&untouched_connections_map, &coordinates, *id)
            })
        else {
            assert_eq!(all_ids.len(), 1, "Only one left");
            coordinates[all_ids[0]] = (row, col);
            break;
        };

        let mut handled: Vec<usize> = Vec::with_capacity(4 + (all_ids.len().isqrt() - 2) * 4);

        coordinates[top_left_corner] = (row, col);
        handled.push(top_left_corner);

        let mut direction_index = 0;
        let mut previous = usize::MAX; // just an invalid index to start
        let mut current = top_left_corner;

        loop {
            let (next, is_corner) = find_next_side(
                &connections_map,
                &untouched_connections_map,
                &coordinates,
                previous,
                current,
            );
            previous = current;
            current = next;
            let (row_inc, col_inc) = DIRECTIONS[direction_index];
            row = (row as isize + row_inc) as usize;
            col = (col as isize + col_inc) as usize;
            coordinates[current] = (row, col);
            handled.push(current);

            if is_corner {
                direction_index += 1;
                // We found back the first corner
                if direction_index == 4 {
                    col += 1;
                    row += 1;
                    break;
                }
            }
        }

        // O(n²) but handled is small, so should be faster than a hashset in practice
        all_ids.retain(|id| !handled.contains(id));
        for connections in connections_map.iter_mut() {
            connections.retain(|id| !handled.contains(id));
        }
    }

    const PROBLEM_ID_1: (isize, isize) = (47, 30);
    const PROBLEM_ID_2: (isize, isize) = (29, 59);
    const PROBLEM_ID_3: (isize, isize) = (56, 35);
    const PROBLEM_TARGET_ID: usize = 2026;

    const EXAMPLE_ID_1: (isize, isize) = (11, 20);
    const EXAMPLE_ID_2: (isize, isize) = (10, 22);
    const EXAMPLE_ID_3: (isize, isize) = (12, 20);
    const EXAMPLE_TARGET_ID: usize = 7;
    let position_id_1: (isize, isize);
    let position_id_2: (isize, isize);
    let position_id_3: (isize, isize);
    let target_id: usize;
    // If we are dealing with the example, quick hack
    if data.len() < 10 {
        position_id_1 = EXAMPLE_ID_1;
        position_id_2 = EXAMPLE_ID_2;
        position_id_3 = EXAMPLE_ID_3;
        target_id = EXAMPLE_TARGET_ID;
    } else {
        position_id_1 = PROBLEM_ID_1;
        position_id_2 = PROBLEM_ID_2;
        position_id_3 = PROBLEM_ID_3;
        target_id = PROBLEM_TARGET_ID;
    }

    // (x, y), (x,-y), (-x, y), (-x, -y), and (y, x), (y,-x), (-y,x), (-y, -x)
    // (negate a, negate b, swap)
    const ALTERNATIVE_GRID_MODS: [(bool, bool, bool); 8] = [
        (false, false, false), // x, y
        (false, true, false),  // x, -y
        (true, false, false),  // -x, y
        (true, true, false),   // -x, -y
        (false, false, true),  // y, x
        (false, true, true),   // y, -x
        (true, false, true),   // -y, x
        (true, true, true),    // -y, -x
    ];

    fn apply_grid_mod(coordinates: (usize, usize), grid_mod: (bool, bool, bool)) -> (isize, isize) {
        let (negate_a, negate_b, swap_a_b) = grid_mod;
        let (row, col) = coordinates;
        let mut row = row as isize;
        let mut col = col as isize;

        if swap_a_b {
            std::mem::swap(&mut row, &mut col);
        }

        if negate_a {
            row = -row;
        }
        if negate_b {
            col = -col;
        }

        (row, col)
    }

    let (row_id_1, col_id_1) = position_id_1;
    let (row_id_2, col_id_2) = position_id_2;
    let (row_id_3, col_id_3) = position_id_3;
    /*let row_offset_1_and_2 = row_id_1 - row_id_2;
    let row_offset_2_*/
    for grid_mod in &ALTERNATIVE_GRID_MODS {
        let (grid_row_id_1, grid_col_id_1) = apply_grid_mod(coordinates[1], *grid_mod);
        let (grid_row_id_2, grid_col_id_2) = apply_grid_mod(coordinates[2], *grid_mod);
        let (grid_row_id_3, grid_col_id_3) = apply_grid_mod(coordinates[3], *grid_mod);

        let row_offset = row_id_1 - grid_row_id_1;
        let col_offset = col_id_1 - grid_col_id_1;

        if row_id_2 == grid_row_id_2 + row_offset
            && col_id_2 == grid_col_id_2 + col_offset
            && row_id_3 == grid_row_id_3 + row_offset
            && col_id_3 == grid_col_id_3 + col_offset
        {
            let target_coordinates = coordinates[target_id];
            let (mut target_row, mut target_col) = apply_grid_mod(target_coordinates, *grid_mod);
            target_row += row_offset;
            target_col += col_offset;
            return format!("{target_row},{target_col}");
        }
    }

    unreachable!("Hopefully");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_day_06_part_1() {
        assert_eq!(day_06_part_1(EXAMPLE), 6);
    }

    #[test]
    fn test_day_06_part_2() {
        assert_eq!(day_06_part_2(EXAMPLE), "12,22");
    }
}
