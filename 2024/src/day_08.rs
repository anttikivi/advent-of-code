use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

pub fn run() {
    println!("***     Advent of Code 2024      ***");
    println!("--- Day 8: Resonant Collinearity ---");

    part1();
    part2();
}

fn part1() {
    let input = std::fs::read_to_string("input/day-08.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut antennae: HashMap<char, Vec<(i32, i32)>> = HashMap::new();
    let mut y = 0;
    let mut x;

    let mut width = 0;
    let height;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        x = 0;

        for c in line.chars() {
            if c != '.' {
                antennae.entry(c).or_default().push((x, y));
            }

            x += 1;
        }

        y += 1;

        // This is so lazy.
        width = std::cmp::max(width, x);
    }

    // This, again, is so lazy.
    height = y;

    let mut antinodes = HashSet::new();

    for list in antennae.values() {
        for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                let (x1, y1) = list[i];
                let (x2, y2) = list[j];

                let a1 = (2 * x1 - x2, 2 * y1 - y2);
                let a2 = (2 * x2 - x1, 2 * y2 - y1);

                for (ax, ay) in [a1, a2] {
                    if 0 <= ax && ax < width && 0 <= ay && ay < height {
                        antinodes.insert((ax, ay));
                    }
                }
            }
        }
    }

    let total = antinodes.len();

    let d = start.elapsed();

    println!("Part 1: there are {total} antinode locations");
    println!("Part 1 ran for {:?}", d);
}

fn part2() {
    let input = std::fs::read_to_string("input/day-08.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut antennae: HashMap<char, Vec<(i32, i32)>> = HashMap::new();
    let mut y = 0;
    let mut x;

    let mut width = 0;
    let height;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        x = 0;

        for c in line.chars() {
            if c != '.' {
                antennae.entry(c).or_default().push((x, y));
            }

            x += 1;
        }

        y += 1;

        // This is so lazy.
        width = std::cmp::max(width, x);
    }

    // This, again, is so lazy.
    height = y;

    let mut antinodes = HashSet::new();

    for list in antennae.values() {
        if list.len() < 2 {
            continue;
        }

        for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                let (x1, y1) = list[i];
                let (x2, y2) = list[j];

                let dx = x1 - x2;
                let dy = y1 - y2;

                let g = gcd(dx.abs(), dy.abs());
                let step = (dx / g, dy / g);

                let mut x = x1;
                let mut y = y1;

                loop {
                    x -= step.0;
                    y -= step.1;

                    if x < 0 || y < 0 || x >= width || y >= height {
                        break;
                    }

                    antinodes.insert((x, y));
                }

                let mut x = x1;
                let mut y = y1;

                loop {
                    if x < 0 || y < 0 || x >= width || y >= height {
                        break;
                    }

                    antinodes.insert((x, y));

                    x += step.0;
                    y += step.1;
                }
            }
        }
    }

    let total = antinodes.len();

    let d = start.elapsed();

    println!("Part 2: there are {total} antinode locations");
    println!("Part 2 ran for {:?}", d);
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let tmp = b;
        b = a % b;
        a = tmp;
    }

    a.abs()
}
