use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

enum Direction {
    Up,
    Right,
    Down,
    Left,
}

pub fn run() {
    println!("***  Advent of Code 2024   ***");
    println!("--- Day 6: Guard Gallivant ---");

    part1();
}

fn part1() {
    let input = std::fs::read_to_string("input/day-06.txt").expect("failed to read the input file");

    let start = Instant::now();

    // (0, 0) is top-left corner. True means that the tile has an obstacle.
    let mut map = HashMap::new();
    let mut max_x = 0;
    let mut max_y = 0;
    let mut pos = (-1, -1);

    for s in input.lines() {
        max_x = 0;

        for c in s.chars() {
            if c == '.' {
                map.insert((max_x, max_y), false);
            } else if c == '^' {
                pos = (max_x, max_y);
                map.insert((max_x, max_y), false);
            } else {
                map.insert((max_x, max_y), true);
            }

            max_x += 1;
        }

        max_y += 1;
    }

    let mut direction = Direction::Up;
    let mut visited = HashSet::new();

    visited.insert(pos);

    loop {
        let mut next = pos;

        match direction {
            Direction::Up => next.1 -= 1,
            Direction::Right => next.0 += 1,
            Direction::Down => next.1 += 1,
            Direction::Left => next.0 -= 1,
        };

        if next.0 >= max_x || next.0 < 0 || next.1 >= max_y || next.1 < 0 {
            break;
        }

        if *map.get(&next).unwrap() {
            direction = match direction {
                Direction::Up => Direction::Right,
                Direction::Right => Direction::Down,
                Direction::Down => Direction::Left,
                Direction::Left => Direction::Up,
            };

            continue;
        }

        pos = next;
        visited.insert(pos);
    }

    let sum = visited.len();

    let d = start.elapsed();

    println!("Part 1: the guard visited {sum} distinct positions");
    println!("Part 1 ran for {:?}", d);
}
