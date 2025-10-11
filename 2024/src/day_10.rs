use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Instant,
};

pub fn run() {
    println!("*** Advent of Code 2024 ***");
    println!("--- Day 10: Hoof It ---");

    let input = std::fs::read_to_string("input/day-10.txt").expect("failed to read the input file");
    let map = parse_input(&input);

    part1(&map);
    part2(&map);
}

fn part1(map: &[Vec<u8>]) {
    let start = Instant::now();

    let mut memo: HashMap<(usize, usize), Rc<HashSet<(usize, usize)>>> = HashMap::new();
    let total: usize = coords(map)
        .filter(|&(x, y)| map[y][x] == 0)
        .map(|(x, y)| find_paths(x, y, map, &mut memo).len())
        .sum();

    let d = start.elapsed();

    println!("Part 1: sum of the trailhead scores is {total}");
    println!("Part 1 ran for {:?}", d);
}

fn part2(map: &[Vec<u8>]) {
    let start = Instant::now();

    let mut memo: HashMap<(usize, usize), usize> = HashMap::new();
    let total: usize = coords(map)
        .filter(|&(x, y)| map[y][x] == 0)
        .map(|(x, y)| count_paths(x, y, map, &mut memo))
        .sum();

    let d = start.elapsed();

    println!("Part 2: sum of the trailhead ratings is {total}");
    println!("Part 2 ran for {:?}", d);
}

fn parse_input(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| c.to_digit(10).unwrap() as u8)
                .collect()
        })
        .collect()
}

fn coords(map: &[Vec<u8>]) -> impl Iterator<Item = (usize, usize)> + '_ {
    map.iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, _)| (x, y)))
}

fn neighbors(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> impl Iterator<Item = (usize, usize)> {
    let dirs = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    dirs.into_iter().filter_map(move |(dx, dy)| {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        (0 <= nx && 0 <= ny && nx < width as isize && ny < height as isize)
            .then(|| (nx as usize, ny as usize))
    })
}

fn find_paths(
    x: usize,
    y: usize,
    map: &[Vec<u8>],
    memo: &mut HashMap<(usize, usize), Rc<HashSet<(usize, usize)>>>,
) -> Rc<HashSet<(usize, usize)>> {
    if let Some(rc) = memo.get(&(x, y)) {
        return rc.clone();
    }

    if map[y][x] == 9 {
        let ends = Rc::new(HashSet::from([(x, y)]));
        memo.insert((x, y), ends.clone());
        return ends;
    }

    let mut results = HashSet::new();
    let current = map[y][x];

    for (nx, ny) in
        neighbors(x, y, map[0].len(), map.len()).filter(|&(nx, ny)| map[ny][nx] == current + 1)
    {
        results.extend(find_paths(nx, ny, map, memo).iter());
    }

    Rc::clone(memo.entry((x, y)).or_insert_with(|| Rc::new(results)))
}

fn count_paths(
    x: usize,
    y: usize,
    map: &[Vec<u8>],
    memo: &mut HashMap<(usize, usize), usize>,
) -> usize {
    if let Some(&result) = memo.get(&(x, y)) {
        return result;
    }

    if map[y][x] == 9 {
        memo.insert((x, y), 1);
        return 1;
    }

    let current = map[y][x];
    let total = neighbors(x, y, map[0].len(), map.len())
        .filter(|&(nx, ny)| map[ny][nx] == current + 1)
        .map(|(nx, ny)| count_paths(nx, ny, map, memo))
        .sum();

    memo.insert((x, y), total);

    total
}
