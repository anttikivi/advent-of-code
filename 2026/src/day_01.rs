use std::{cmp::Reverse, collections::HashMap, fs};

pub fn run() {
    eprintln!("*** Advent of Code 2026 ***");
    eprintln!("---  Day 1: Dusty Shed  ---");
    let input = fs::read_to_string("input/day-01.txt").expect("input file is read");
    let part1 = part1(&input);
    println!("{part1}");
    let part2 = part2(&input);
    println!("{part2}");
}

fn part1(input: &str) -> i32 {
    let mut counts: Vec<_> = input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i32>().expect("line is an integer"))
        .fold(HashMap::new(), |mut counts, id| {
            *counts.entry(id).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .collect();
    counts.sort_unstable_by_key(|&(_, n)| Reverse(n));
    counts.into_iter().take(3).map(|(k, _)| k).product()
}

fn part2(input: &str) -> i32 {
    let mut counts: Vec<_> = input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i32>().expect("line is an integer"))
        .fold(HashMap::new(), |mut counts, id| {
            *counts.entry(id).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .collect();
    counts.sort_unstable_by_key(|&(_, n)| n);
    counts.into_iter().take(3).map(|(k, _)| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
