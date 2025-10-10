use std::{collections::HashSet, time::Instant};

pub fn run() {
    println!("*** Advent of Code 2024  ***");
    println!("--- Day 7: Bridge Repair ---");

    part1();
    part2();
}

fn part1() {
    let input = std::fs::read_to_string("input/day-07.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut total = 0;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split(':').collect();
        let target = parts[0].trim().parse::<i64>().unwrap();
        let nums: Vec<i64> = parts[1]
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        if is_valid(target, &nums) {
            total += target;
        }
    }

    let d = start.elapsed();

    println!("Part 1: total calibration result is {total}");
    println!("Part 1 ran for {:?}", d);
}

fn part2() {
    let input = std::fs::read_to_string("input/day-07.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut total = 0;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split(':').collect();
        let target = parts[0].trim().parse::<i64>().unwrap();
        let nums: Vec<i64> = parts[1]
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        if is_valid_with_concat(target, &nums) {
            total += target;
        }
    }

    let d = start.elapsed();

    println!("Part 2: total calibration result is {total}");
    println!("Part 2 ran for {:?}", d);
}

fn is_valid(target: i64, nums: &[i64]) -> bool {
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    stack.push((1, nums[0]));

    while let Some((i, val)) = stack.pop() {
        if i == nums.len() {
            if val == target {
                return true;
            }

            continue;
        }

        if !seen.insert((i, val)) {
            continue;
        }

        let next = nums[i];

        if val <= target {
            stack.push((i + 1, val + next));
            stack.push((i + 1, val * next));
        }
    }

    false
}

fn digits(mut n: i64) -> i64 {
    if n == 0 {
        return 10;
    }

    let mut factor = 1;

    while n > 0 {
        factor *= 10;
        n /= 10;
    }

    factor
}

fn is_valid_with_concat(target: i64, nums: &[i64]) -> bool {
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    stack.push((1, nums[0]));

    while let Some((i, val)) = stack.pop() {
        if i == nums.len() {
            if val == target {
                return true;
            }

            continue;
        }

        if !seen.insert((i, val)) {
            continue;
        }

        let next = nums[i];

        if val <= target {
            stack.push((i + 1, val + next));
            stack.push((i + 1, val * next));
            stack.push((i + 1, val * digits(next) + next));
        }
    }

    false
}
