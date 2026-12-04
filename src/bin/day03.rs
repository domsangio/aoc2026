use std::collections::HashSet;

fn parse_input(input: &str) -> (Vec<(usize, usize)>, HashSet<(usize, usize)>) {
    let points: Vec<(usize, usize)> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.trim()
                .chars()
                .enumerate()
                .filter_map(move |(col, c)| (c == '#').then_some((row, col)))
        })
        .collect();
    let points_set: HashSet<(usize, usize)> = HashSet::from_iter(points.clone().into_iter());

    (points, points_set)
}

fn part1(input: &str) -> u64 {
    let (points, points_set) = parse_input(input);

    // println!("Points: {:?}", points);

    let mut num_squares = 0;
    for top_left in 0..(points.len() - 1) {
        for top_right in (top_left + 1)..points.len() {
            // ensure they are on the same row
            let top_left_point = points[top_left];
            let top_right_point = points[top_right];

            // println!(
            //     "Top left point: {:?} Top right point: {:?}",
            //     top_left_point, top_right_point
            // );

            if top_left_point.0 != top_right_point.0 {
                continue;
            }

            // bottom left is top_left.0 + side
            // bottom right is top_right.0 + side
            let side_length = top_right_point.1 - top_left_point.1;
            // println!("Side length: {}", side_length);

            if points_set.contains(&(top_left_point.0 + side_length, top_left_point.1))
                && points_set.contains(&(top_right_point.0 + side_length, top_right_point.1))
            {
                num_squares += 1;
            }
        }
    }

    num_squares
}

fn part2(input: &str) -> u64 {
    let (points, points_set) = parse_input(input);
    println!("Points: {:?}", points);
    let mut num_squares = 0;
    for top_left in 0..(points.len() - 1) {
        for top_right in (top_left + 1)..points.len() {
            // .#...
            // ....#
            // .....
            // #....
            // ...#.

            /***
             * p0 = 0,1
             * p1 = 1,4
             *
             * Delta = (+1, +3)
             *
             * from p1 to p2, we have (+3, -1)
             *
             * from p2 to p3 we have (-1, -3)
             *
             * from p3 to p0 we have (-3, +1)
             *
             * Equation thus is given p0 and p1 with delta
             * p2 = p1 + (dy,-dx)
             * p3 = p0 + (dy,-dx)
             */

            let p0 = points[top_left];
            let p1 = points[top_right];
            // println!("P0: {:?}, P1: {:?}", p0, p1);
            if p1.0 < p0.0 || p1.1 < p0.1 {
                continue;
            }
            let dx = p1.0 - p0.0;
            let dy = p1.1 - p0.1;

            if p1.1 < dx || p0.1 < dx || dy == 0 {
                continue;
            }

            let p2 = (p1.0 + dy, p1.1 - dx);
            let p3 = (p0.0 + dy, p0.1 - dx);

            // println!(
            //     "Points now: p0: {:?}, p1: {:?}, p2: {:?}, p3: {:?}",
            //     p0, p1, p2, p3
            // );

            // println!("Side length: {}", side_length);

            if points_set.contains(&p2) && points_set.contains(&p3) {
                println!(
                    "Points now: p0: {:?}, p1: {:?}, p2: {:?}, p3: {:?}",
                    p0, p1, p2, p3
                );
                println!("Bingo square");
                num_squares += 1;
            }
        }
    }

    num_squares
}

fn main() {
    let input = aoc_2026::read_input(3);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // four small squares and one large
    const EXAMPLE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn test_part1_more_examples() {
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1),
            (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
            (".....\n.....\n.##..\n.##..\n.....\n", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
            ("#..#\n.##.\n.##.\n#..#\n", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
            ("#####\n#####\n#####\n#####\n#####\n", 30),
        ];
        for (map, expected) in cases {
            assert_eq!(part1(map), expected, "map:\n{map}");
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
    }

    #[test]
    fn test_part2_more_examples() {
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1),
            (".#...\n....#\n.....\n#....\n...#.\n", 1),
            ("..#..\n.....\n#...#\n.....\n..#..\n", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
                6,
            ),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
                196,
            ),
        ];
        for (map, expected) in cases {
            assert_eq!(part2(map), expected, "map:\n{map}");
        }
    }
}
