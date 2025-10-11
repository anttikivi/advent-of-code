use std::{collections::HashMap, time::Instant};

pub fn run() {
    println!("*** Advent of Code 2024 ***");
    println!("--- Day 11: Plutonian Pebbles ---");

    let input = std::fs::read_to_string("input/day-11.txt").expect("failed to read the input file");
    let stones: Vec<u64> = input
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();

    part1(&stones);
    part2(&stones);
}

fn part1(stones: &Vec<u64>) {
    let start = Instant::now();

    let mut memo = HashMap::new();
    let result: u64 = stones.iter().map(|&s| count_stones(s, 25, &mut memo)).sum();

    let d = start.elapsed();

    println!("Part 1: there is {result} stones after 25 blinks");
    println!("Part 1 ran for {:?}", d);
}

fn part2(stones: &Vec<u64>) {
    let start = Instant::now();

    let mut memo = HashMap::new();
    let result: u64 = stones.iter().map(|&s| count_stones(s, 75, &mut memo)).sum();

    let d = start.elapsed();

    println!("Part 2: there is {result} stones after 75 blinks");
    println!("Part 2 ran for {:?}", d);
}

fn count_stones(stone: u64, steps: u64, memo: &mut HashMap<(u64, u64), u64>) -> u64 {
    if steps == 0 {
        return 1;
    }

    if let Some(&cached) = memo.get(&(stone, steps)) {
        return cached;
    }

    let result: u64 = blink_stone(stone)
        .into_iter()
        .map(|s| count_stones(s, steps - 1, memo))
        .sum();

    memo.insert((stone, steps), result);

    result
}

fn blink_stone(n: u64) -> Vec<u64> {
    if n == 0 {
        vec![1]
    } else {
        let d = digits(n);

        if d % 2 == 0 {
            let (left, right) = split_digits(n, d);
            vec![left, right]
        } else {
            vec![n * 2024]
        }
    }
}

fn digits(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n.ilog10() as u64 + 1
    }
}

fn split_digits(n: u64, digits: u64) -> (u64, u64) {
    let d = 10_u64.pow((digits / 2) as u32);
    (n / d, n % d)
}
