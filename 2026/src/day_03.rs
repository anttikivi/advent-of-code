use std::{
    collections::{HashMap, HashSet},
    fs,
    ops::{Add, Sub},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Vec2 {
    x: i32,
    y: i32,
}

impl Vec2 {
    fn rotate_90(self) -> Self {
        let x = self.x;
        Self { x: -self.y, y: x }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

pub fn run() {
    eprintln!("*** Advent of Code 2026 ***");
    eprintln!("--- Day 3: Foggy Forest ---");
    let input = fs::read_to_string("input/day-03.txt").expect("input file is read");
    let part1 = part1(&input);
    println!("{part1}");
    let part2 = part2(&input);
    println!("{part2}");
}

fn part1(input: &str) -> usize {
    let mut trees = HashSet::new();
    let mut rows = HashMap::new();
    for (y, line) in input.trim().lines().enumerate() {
        let mut row = Vec::new();
        for (x, c) in line.trim().char_indices() {
            if c == '#' {
                trees.insert((x, y));
                row.push(x);
            }
        }
        rows.insert(y, row);
    }

    let mut result = 0;

    for (x, y) in &trees {
        if let Some(row) = rows.get(y) {
            for m in row.iter().filter(|u| **u > *x) {
                let dx = m - x;
                let n = y + dx;
                if trees.contains(&(*x, n)) && trees.contains(&(*m, n)) {
                    result += 1;
                }
            }
        } else {
            continue;
        }
    }

    result
}

fn part2(input: &str) -> usize {
    let mut trees = HashSet::new();
    // Reverse the order to have the math not require so much head-scratching.
    for (y, line) in input.trim().lines().rev().enumerate() {
        for (x, c) in line.trim().chars().enumerate() {
            if c == '#' {
                trees.insert(Vec2 {
                    x: x as i32,
                    y: y as i32,
                });
            }
        }
    }

    let mut result = 0;

    for a in &trees {
        for b in trees.iter().filter(|v| v.x >= a.x && v.y > a.y) {
            let v = *b - *a;
            let w = v.rotate_90();
            if trees.contains(&(*a + w)) && trees.contains(&(*b + w)) {
                result += 1;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let examples = [
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ];
        for (s, n) in examples {
            assert_eq!(part1(s), n);
        }
    }

    #[test]
    fn part2_examples() {
        let examples = [
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ];
        for (s, n) in examples {
            assert_eq!(part2(s), n);
        }
    }
}
