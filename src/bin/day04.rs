use std::collections::HashSet;

fn find_moves(line: Vec<char>) -> u64 {
    // window has to at least have the amount of distinct chars (non '?')
    let num_distinct_chars = line
        .iter()
        .copied()
        .filter(|c| *c != '?')
        .collect::<HashSet<char>>()
        .len();

    // 0 and 1 are special cases
    if num_distinct_chars < 2 {
        return 1;
    }

    'answer_loop: for window_size in num_distinct_chars..(line.len() + 1) {
        let mut line_with_appended_wildcards = line.clone();
        for _ in 0..(window_size - line.len().rem_euclid(window_size)) {
            line_with_appended_wildcards.push('?');
        }

        let chunks = line_with_appended_wildcards
            .chunks(window_size)
            .collect::<Vec<_>>();
        let mut current_pattern = chunks[0].to_owned();
        for window in chunks.into_iter().skip(1) {
            // check if possible with current pattern
            // current_pattern is the accumulated, the '?' get disambiguated there
            for i in 0..current_pattern.len() {
                // if window is a ? good to go
                if window[i] == '?' {
                    continue;
                }
                // if window is not a ?, either disambiguate the pattern
                // or confirm the match
                if current_pattern[i] == '?' {
                    current_pattern[i] = window[i];
                } else if current_pattern[i] != window[i] {
                    // window doesnt work, continue main loop
                    continue 'answer_loop;
                }
            }
        }

        // successful window size
        return window_size as u64;
    }

    line.len() as u64
}

fn part1(input: &str) -> u64 {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .fold(0, |acc, line| acc + find_moves(line))
}

// im a little surprised this worked?
fn part2(input: &str) -> u64 {
    find_moves(
        input
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<Vec<char>>(),
    )
}

fn main() {
    let input = aoc_2026::read_input(4);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn test_part1_each_barcode() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (barcode, expected) in cases {
            assert_eq!(part1(barcode), expected, "barcode {barcode}");
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
