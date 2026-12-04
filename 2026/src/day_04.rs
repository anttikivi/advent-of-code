use std::fs;

pub fn run() {
    eprintln!("*** Advent of Code 2026  ***");
    eprintln!("--- Day 4: Perilous Pier ---");
    let input = fs::read_to_string("input/day-04.txt").expect("input file is read");
    let part1 = part1(&input);
    println!("{part1}");
    let part2 = part2(&input);
    println!("{part2}");
}

fn part1(input: &str) -> usize {
    let mut result = 0;
    for line in input.trim().lines() {
        let mut round = 1;
        'outer: loop {
            let mut chars = vec!['?'; round];
            for (i, c) in line.chars().enumerate() {
                // SAFETY: The vector is pre-filled so unchecked getting is safe
                // to do.
                unsafe {
                    let a = chars.get_unchecked_mut(i % round);
                    if c == '?' {
                        continue;
                    }
                    if *a == '?' {
                        if c != '?' {
                            *a = c;
                        }
                        continue;
                    }
                    if c != *a {
                        round += 1;
                        continue 'outer;
                    }
                }
            }
            break;
        }
        result += round;
    }

    result
}

fn part2(input: &str) -> usize {
    let mut round = 1;
    'outer: loop {
        let mut chars = vec!['?'; round];
        for (i, c) in input
            .trim()
            .chars()
            .filter(|c| !c.is_whitespace())
            .enumerate()
        {
            // SAFETY: The vector is pre-filled so unchecked getting is safe
            // to do.
            unsafe {
                let a = chars.get_unchecked_mut(i % round);
                if c == '?' {
                    continue;
                }
                if *a == '?' {
                    if c != '?' {
                        *a = c;
                    }
                    continue;
                }
                if c != *a {
                    round += 1;
                    continue 'outer;
                }
            }
        }
        break;
    }

    round
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            ),
            16
        );
    }

    #[test]
    fn part2_examples() {
        assert_eq!(
            part2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16
        );
    }
}
