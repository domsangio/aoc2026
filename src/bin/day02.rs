use std::collections::HashMap;

fn map_color(c: char) -> i8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

fn part1(input: &str) -> u64 {
    let mut distance = 0_u64;
    let _ = input.trim().chars().into_iter().fold(0, |acc, c| {
        let mapped_char = map_color(c);
        let mut traversed = (mapped_char - acc).rem_euclid(6);
        if traversed == 0 {
            traversed = 6;
        }

        distance += traversed as u64;

        (acc + traversed).rem_euclid(6)
    });

    distance
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct RemainingMoves {
    pub moves_left: HashMap<i8, u16>,
}

impl RemainingMoves {
    // if there are moves left
    fn is_empty(&self) -> bool {
        !self.moves_left.values().any(|x| *x > 0)
    }

    // i think we want two things we want which letter is next best and how far did that move us
    //
    // So to do that we pick what would give us the furthest distance, which would be our current
    // pos and walk backwards mod 6. At each step, the distance traveled is curr pos % 6 - offset
    // and the numeral that corresponds to is the char that is at this same value. this is duplicated
    // i think, but that would mean distance traveled now is pos % 6 - offset, and that char is pos + (pos % 6 - offset)
    fn next_best_move(&mut self, pos: u64) -> u64 {
        // so lets find best move

        for jump in (0..7).rev() {
            let next_pos = pos + jump as u64;
            let move_to_get_there = next_pos.rem_euclid(6);
            if let Some(moves_left) = self.moves_left.get_mut(&(move_to_get_there as i8))
                && *moves_left > 0
            {
                println!(
                    "Current pos: {} and jumping {} with move: {}",
                    pos, jump, move_to_get_there
                );
                *moves_left -= 1;
                return next_pos;
            }
        }
        panic!("");
    }

    fn first_move(&mut self) -> u64 {
        for moves in 0..6 {
            let longest_first_move = 6 - moves as i8;
            if let Some(moves_left) = self.moves_left.get_mut(&(longest_first_move.rem_euclid(6)))
                && *moves_left > 0
            {
                *moves_left -= 1;
                return longest_first_move as u64;
            }
        }
        panic!("First move broken")
    }
}

// prints non-zero counts sorted by key, e.g. {0: 2, 4: 1}
impl std::fmt::Display for RemainingMoves {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut entries: Vec<(&i8, &u16)> =
            self.moves_left.iter().filter(|(_, n)| **n > 0).collect();
        entries.sort();
        let parts: Vec<String> = entries.iter().map(|(k, n)| format!("{k}: {n}")).collect();
        write!(f, "{{{}}}", parts.join(", "))
    }
}

// map from color mapping (r->0) to remaining moves
impl From<&HashMap<i8, u16>> for RemainingMoves {
    fn from(map: &HashMap<i8, u16>) -> RemainingMoves {
        return RemainingMoves {
            moves_left: map.clone(),
        };
    }
}

// thinking napsack problem is an easy way to solve this, but i dont know the napsack problem
// so i may need to study that
// fn part2(input: &str) -> u64 {
//     let _ = input;
//     // let mut counts: HashMap<i8, u16> = HashMap::new();
//     let occurances = input.trim().chars().map(map_color).fold(
//         HashMap::from([(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]),
//         |mut counts, c| {
//             *counts.entry(c).or_insert(0) += 1;
//             counts
//         },
//     );
//     println!("Occurances: {:?}", occurances);
//     let remaining_moves = RemainingMoves::from(occurances);
//     let curr_pos: u64 = 0;
//     let mut queue: VecDeque<(u64, RemainingMoves)> = VecDeque::new();
//     queue.push_back((curr_pos, remaining_moves));

//     // seen of move set to distance
//     let mut seen: HashMap<RemainingMoves, u64> = HashMap::new();

//     while !queue.is_empty() {
//         let (curr_pos, curr_moveset) = queue.pop_front().unwrap();
//         if let Some(seen_pos) = seen.get(&curr_moveset) {
//             if *seen_pos >= curr_pos {
//                 // seen it before and its further so skip this iteration
//                 continue;
//             }
//         }
//         // either we beat it or we havent seen it, either way insert
//         seen.insert(curr_moveset, curr_pos);

//         // queue next moves
//         // TODO clean up and iterate more cleanly
//         if curr_moveset.r_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('r'));
//             let rem_moveset = curr_moveset.take_char('r');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         } else if curr_moveset.o_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('o'));
//             let rem_moveset = curr_moveset.take_char('o');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         } else if curr_moveset.y_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('y'));
//             let rem_moveset = curr_moveset.take_char('y');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         } else if curr_moveset.g_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('g'));
//             let rem_moveset = curr_moveset.take_char('g');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         } else if curr_moveset.b_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('b'));
//             let rem_moveset = curr_moveset.take_char('b');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         } else if curr_moveset.v_left > 0 {
//             let next_pos = increment_position(curr_pos.rem_euclid(6) as i8, map_color('v'));
//             let rem_moveset = curr_moveset.take_char('v');
//             queue.push_back((curr_pos + next_pos as u64, rem_moveset));
//         }
//     }

//     let empty_moves = RemainingMoves::default();
//     *seen.get(&empty_moves).unwrap()
// }

fn part2(input: &str) -> u64 {
    let occurances = input.trim().chars().map(map_color).fold(
        HashMap::from([(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]),
        |mut counts, c| {
            *counts.entry(c).or_insert(0) += 1;
            counts
        },
    );

    let mut remaining_moves = RemainingMoves::from(&occurances);

    // handle first move special because i used unsigned
    let mut curr_pos = remaining_moves.first_move();

    while !remaining_moves.is_empty() {
        println!("Remaining Moves: {}", remaining_moves);
        curr_pos = remaining_moves.next_best_move(curr_pos);
    }

    curr_pos
}

fn main() {
    let input = aoc_2026::read_input(2);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb\n";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn test_part1_more_examples() {
        for (program, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            assert_eq!(part1(program), expected, "program {program}");
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb\n"), 32); // rearranged to rrbbyy
    }

    #[test]
    fn test_part2_more_examples() {
        for (program, expected) in [
            ("vrvbvg", 33), // rearranged to rvvvbg
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(part2(program), expected, "program {program}");
        }
    }
}
