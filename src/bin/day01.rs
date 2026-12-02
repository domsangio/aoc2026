use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    // part 1 is top 3 occurances
    let mut map: HashMap<u64, u64> = HashMap::new();
    input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .for_each(|num| *map.entry(num).or_insert(0) += 1);

    // top 3 will be sorted according to comparison

    let mut map_iter = map.into_iter();
    let mut top_3: Vec<_> = map_iter.by_ref().take(3).collect();
    for (k, v) in map_iter {
        // println!("Current top_3: {:?}", top_3);
        if let Some(insert_index) = top_3
            .iter()
            .copied()
            .position(|(_, top_3_occurance)| v >= top_3_occurance)
        {
            // if this value in our map of occurances is larger, insert at index 0 shift rest over, drop last value
            top_3.insert(insert_index, (k, v));
            top_3.pop();
        }
    }

    return top_3.iter().fold(1_u64, |a, (b, _)| a * *b);
}

fn part2(input: &str) -> u64 {
    // part 1 is top 3 occurances
    let mut map: HashMap<u64, u64> = HashMap::new();
    input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .for_each(|num| *map.entry(num).or_insert(0) += 1);

    let mut items: Vec<_> = map.into_iter().collect();

    // lazy to do desc instead of asc, so just sorted here :P
    items.sort_by(|a, b| a.1.cmp(&b.1));

    println!("sorted vec: {:?}", items);

    items
        .into_iter()
        .take(3)
        .fold(1, |accum, num| accum * num.0)
}

fn main() {
    let input = aoc_2026::read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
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
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
