use regex::Regex;
use std::collections::{HashSet, VecDeque};

#[derive(Debug)]
enum MicrowaveButton {
    Append { digit: i32 },
    Multiply { digit: i32 },
    Divide { digit: i32 },
    Replace { src_digit: i32, dst_digit: i32 },
    Octal,
    Backspace,
}

impl std::fmt::Display for MicrowaveButton {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MicrowaveButton::Append { digit } => write!(f, "[{digit}]"),
            MicrowaveButton::Multiply { digit } => write!(f, "[*{digit}]"),
            MicrowaveButton::Divide { digit } => write!(f, "[/{digit}]"),
            MicrowaveButton::Replace {
                src_digit,
                dst_digit,
            } => write!(f, "[{src_digit}->{dst_digit}]"),
            MicrowaveButton::Octal => write!(f, "[oct]"),
            MicrowaveButton::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn parse_buttons(input: &str) -> Vec<MicrowaveButton> {
    let append_regex = Regex::new(r"^\[(\d+)\]$").unwrap();
    let multiply_regex = Regex::new(r"^\[\*(\d+)\]$").unwrap();
    let divide_regex = Regex::new(r"^\[/(\d+)\]$").unwrap();
    let replace_regex = Regex::new(r"^\[(\d+)->(\d+)\]$").unwrap();
    // octal is string match
    // bksp is string match

    input
        .trim()
        .split_whitespace()
        .map(|operation_str| {
            if operation_str == "[oct]" {
                return MicrowaveButton::Octal;
            } else if operation_str == "[bksp]" {
                return MicrowaveButton::Backspace;
            } else if let Some(caps) = append_regex.captures(operation_str) {
                return MicrowaveButton::Append {
                    digit: (caps[1].parse().unwrap()),
                };
            } else if let Some(caps) = multiply_regex.captures(operation_str) {
                return MicrowaveButton::Multiply {
                    digit: caps[1].parse().unwrap(),
                };
            } else if let Some(caps) = divide_regex.captures(operation_str) {
                return MicrowaveButton::Divide {
                    digit: caps[1].parse().unwrap(),
                };
            } else if let Some(caps) = replace_regex.captures(operation_str) {
                return MicrowaveButton::Replace {
                    src_digit: caps[1].parse().unwrap(),
                    dst_digit: caps[2].parse().unwrap(),
                };
            }
            panic!("Incorrect button parse")
        })
        .collect()
}

// not cleanest implementation here not sure how to design this better
fn apply_append(num: i32, digit: i32) -> i32 {
    num * 10 + digit
}

fn apply_multiply(num: i32, digit: i32) -> i32 {
    num * digit
}

fn apply_division(num: i32, digit: i32) -> i32 {
    num / digit
}

fn apply_replace(num: i32, src: i32, dst: i32) -> i32 {
    if num == 0 && src == 0 {
        return dst;
    }
    let mut digits: Vec<i32> = Vec::new();

    let mut curr_num = num;
    while curr_num > 0 {
        digits.push(curr_num % 10);
        curr_num /= 10;
    }
    digits
        .iter()
        .rev()
        .map(|d| if *d == src { dst } else { *d })
        .fold(0, |acc, d| acc * 10 + d)
}

// TODO figure this out better maybe?
fn apply_oct(num: i32) -> i32 {
    format!("{num:o}").parse().unwrap()
}

fn apply_bksp(num: i32) -> i32 {
    num / 10
}

fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    // current num and steps
    let mut to_process: VecDeque<(i32, usize)> = VecDeque::new();
    let mut seen: HashSet<i32> = HashSet::new();
    to_process.push_front((0, 0));

    while !to_process.is_empty() {
        let (curr_num, num_steps) = to_process.pop_front().unwrap();
        if num_steps > 3 {
            // println!("Skipping {} due to steps", curr_num);
            continue;
        } else if !seen.insert(curr_num) {
            // println!("Skipping since we have already seen {}", curr_num);
            continue;
        }

        for button in buttons.iter() {
            let next_num = match *button {
                MicrowaveButton::Append { digit } => apply_append(curr_num, digit),
                MicrowaveButton::Multiply { digit } => apply_multiply(curr_num, digit),
                MicrowaveButton::Divide { digit } => apply_division(curr_num, digit),
                MicrowaveButton::Replace {
                    src_digit,
                    dst_digit,
                } => apply_replace(curr_num, src_digit, dst_digit),
                MicrowaveButton::Octal => apply_oct(curr_num),
                MicrowaveButton::Backspace => apply_bksp(curr_num),
            };

            to_process.push_back((next_num, num_steps + 1));
        }
    }

    let sum: i32 = seen.into_iter().sum();
    sum as u64
}

fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut to_process: VecDeque<i32> = VecDeque::new();
    let mut seen: HashSet<i32> = HashSet::new();
    to_process.push_front(0);

    while !to_process.is_empty() {
        let curr_num = to_process.pop_front().unwrap();
        if !seen.insert(curr_num) {
            // println!("Skipping since we have already seen {}", curr_num);
            continue;
        }

        for button in buttons.iter() {
            let next_num = match *button {
                MicrowaveButton::Append { digit } => apply_append(curr_num, digit),
                MicrowaveButton::Multiply { digit } => apply_multiply(curr_num, digit),
                MicrowaveButton::Divide { digit } => apply_division(curr_num, digit),
                MicrowaveButton::Replace {
                    src_digit,
                    dst_digit,
                } => apply_replace(curr_num, src_digit, dst_digit),
                MicrowaveButton::Octal => apply_oct(curr_num),
                MicrowaveButton::Backspace => apply_bksp(curr_num),
            };

            if next_num <= 9999 {
                to_process.push_back(next_num);
            }
        }
    }

    let sum: i32 = seen.into_iter().sum();
    sum as u64
}

fn main() {
    let input = aoc_2026::read_input(5);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
