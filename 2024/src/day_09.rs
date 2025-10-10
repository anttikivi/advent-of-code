use std::time::Instant;

pub fn run() {
    println!("***  Advent of Code 2024   ***");
    println!("--- Day 9: Disk Fragmenter ---");

    part1();

    // This is way too slow.
    part2();
}

fn part1() {
    let input = std::fs::read_to_string("input/day-09.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut disk: Vec<Option<u64>> = Vec::new();

    let mut i = 0;
    for c in input.trim().chars() {
        let len = c.to_digit(10).unwrap() as u64;

        if i % 2 == 0 {
            for _ in 0..len {
                disk.push(Some(i / 2));
            }
        } else {
            for _ in 0..len {
                disk.push(None);
            }
        }

        i += 1;
    }

    let mut checksum: u64 = 0;
    let mut head = 0;
    let mut tail = disk.len() - 1;
    while head <= tail {
        if disk[head] == None {
            let mut last = disk[tail];

            while last == None {
                tail -= 1;

                last = disk[tail];
            }

            tail -= 1;

            checksum += head as u64 * last.unwrap();
        } else {
            checksum += head as u64 * disk[head].unwrap();
        }

        head += 1;
    }

    let d = start.elapsed();

    println!("Part 1: the checksum is {checksum}");
    println!("Part 1 ran for {:?}", d);
}

fn part2() {
    let input = std::fs::read_to_string("input/day-09.txt").expect("failed to read the input file");

    let start = Instant::now();

    let mut disk = Vec::new();

    let mut id = 0;
    for (i, c) in input.trim().chars().enumerate() {
        let len = c.to_digit(10).unwrap() as usize;

        if i % 2 == 0 {
            for _ in 0..len {
                disk.push(Some(id));
            }

            id += 1;
        } else {
            for _ in 0..len {
                disk.push(None);
            }
        }
    }

    let max_id = id;

    for fid in (0..=max_id).rev() {
        let mut start = None;
        let mut len = 0;
        for (i, b) in disk.iter().enumerate() {
            if *b == Some(fid) {
                if start.is_none() {
                    start = Some(i);
                }
                len += 1;
            }
        }
        let start = match start {
            Some(s) => s,
            None => continue,
        };

        let mut target = None;
        for (s, seg_len) in find_free_segments(&disk) {
            if s + seg_len <= start && seg_len >= len {
                target = Some(s);
                break;
            }
        }

        // If found suitable free space, move it
        if let Some(dest) = target {
            for i in 0..len {
                disk[dest + i] = Some(fid);
                disk[start + i] = None;
            }
        }
    }

    let mut checksum: u64 = 0;

    for (i, b) in disk.iter().enumerate() {
        if let Some(fid) = b {
            checksum += i as u64 * *fid as u64;
        }
    }

    let d = start.elapsed();

    println!("Part 2: the checksum is {checksum}");
    println!("Part 2 ran for {:?}", d);
}

fn find_free_segments(disk: &[Option<u64>]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let mut start = None;
    for (i, block) in disk.iter().enumerate() {
        match (start, block) {
            (Some(s), Some(_)) => {
                result.push((s, i - s));
                start = None;
            }
            (None, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        result.push((s, disk.len() - s));
    }
    result
}
