use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

type Rule = (u32, u32);
type Update = Vec<u32>;

pub fn run() {
    println!("*** Advent of Code 2024 ***");
    println!("--- Day 5: Print Queue  ---");

    part1();
    part2();
}

fn part1() {
    let f = std::fs::read_to_string("input/day-05.txt").expect("failed to read the input file");

    let start = Instant::now();

    let (rules_str, updates_str) = f.split_once("\n\n").unwrap();
    let rules: Vec<Rule> = rules_str
        .lines()
        .map(|line| {
            let (a, b) = line.split_once("|").unwrap();
            return (a.parse().unwrap(), b.parse().unwrap());
        })
        .collect();
    let updates: Vec<Update> = updates_str
        .lines()
        .map(|line| line.split(",").map(|s| s.parse().unwrap()).collect())
        .collect();

    let sum: u32 = updates
        .iter()
        .filter(|update| is_order_correct(update, &rules))
        .map(|update| update[update.len() / 2])
        .sum();

    let d = start.elapsed();

    println!("Part 1: sum of the middle numbers is {sum}");
    println!("Part 1 ran for {:?}", d);
}

fn part2() {
    let f = std::fs::read_to_string("input/day-05.txt").expect("failed to read the input file");

    let start = Instant::now();

    let (rules_str, updates_str) = f.split_once("\n\n").unwrap();
    let rules: Vec<Rule> = rules_str
        .lines()
        .map(|line| {
            let (a, b) = line.split_once("|").unwrap();
            return (a.parse().unwrap(), b.parse().unwrap());
        })
        .collect();
    let updates: Vec<Update> = updates_str
        .lines()
        .map(|line| line.split(",").map(|s| s.parse().unwrap()).collect())
        .collect();

    let sum: u32 = updates
        .iter()
        .filter(|update| !is_order_correct(update, &rules))
        .map(|update| find_middle(update, &rules))
        .sum();

    let d = start.elapsed();

    println!("Part 2: sum of the middle numbers is {sum}");
    println!("Part 2 ran for {:?}", d);
}

fn is_order_correct(update: &[u32], rules: &[(u32, u32)]) -> bool {
    let mut positions = HashMap::new();

    for (i, &page) in update.iter().enumerate() {
        positions.insert(page, i);
    }

    for &(a, b) in rules {
        if let (Some(&ia), Some(&ib)) = (positions.get(&a), positions.get(&b)) {
            if ia > ib {
                return false;
            }
        }
    }

    return true;
}

fn find_middle(update: &[u32], rules: &[(u32, u32)]) -> u32 {
    let pages: HashSet<u32> = update.iter().cloned().collect();
    let mut scores: HashMap<u32, u32> = update.iter().map(|&p| (p, 0)).collect();

    for &(a, b) in rules {
        if pages.contains(&a) && pages.contains(&b) {
            *scores.get_mut(&b).unwrap() += 1;
        }
    }

    let mut by_score: Vec<_> = scores.into_iter().collect();
    by_score.sort_by_key(|&(_, score)| score);

    return by_score[update.len() / 2].0;
}
