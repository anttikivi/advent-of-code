use std::fs;

const PATTERN: &str = "roygbv";

pub fn run() {
    eprintln!("***     Advent of Code 2026     ***");
    eprintln!("--- Day 2: Fulminating Farmland ---");
    let input = fs::read_to_string("input/day-02.txt").expect("input file is read");
    let part1 = part1(&input);
    println!("{part1}");
    let part2 = part2(&input);
    println!("{part2}");
}

fn part1(input: &str) -> usize {
    let mut result = 0;
    let mut current = 'r';
    for c in input.trim().chars() {
        let i = PATTERN
            .find(current)
            .expect("current waypoint is in the pattern");
        let j = PATTERN.find(c).expect("next waypoint is in the pattern");

        if i == j {
            result += PATTERN.len();
        } else if i < j {
            result += j - i;
        } else {
            result += PATTERN.len() - i + j;
        }

        current = c;
    }

    result
}

fn part2(input: &str) -> usize {
    let input = input.trim();
    let mut result = 6 * input.chars().filter(|c| *c == 'r').count();
    let mut i = PATTERN.len() - 1;
    let mut prev = 0;
    while i > 0 {
        let trying = PATTERN
            .as_bytes()
            .get(i)
            .expect("index is within the pattern");
        let found = input.contains(*trying as char);
        if !found {
            i -= 1;
            continue;
        }

        if prev < i {
            result += i - prev;
        } else {
            result += PATTERN.len() - prev + i;
        }
        result += 6 * (input.chars().filter(|c| *c == *trying as char).count() - 1);
        prev = i;
        i -= 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let examples = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (s, n) in examples {
            assert_eq!(part1(s), n);
        }
    }

    #[test]
    fn part2_examples() {
        let examples = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (s, n) in examples {
            assert_eq!(part2(s), n);
        }
    }
}
