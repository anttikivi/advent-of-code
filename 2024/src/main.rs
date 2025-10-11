use std::env;

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;

fn main() {
    let args: Vec<String> = env::args().collect();
    assert_eq!(
        args.len(),
        2,
        "You must pass only the day number as an argument! Now got the following arguments: {args:#?}"
    );
    let day_to_run = args[1].parse::<i32>().unwrap();
    match day_to_run {
        1 => day_01::run(),
        2 => day_02::run(),
        3 => day_03::run(),
        4 => day_04::run(),
        5 => day_05::run(),
        6 => day_06::run(),
        7 => day_07::run(),
        8 => day_08::run(),
        9 => day_09::run(),
        10 => day_10::run(),
        11 => day_11::run(),
        _ => println!("No solution for day {day_to_run}"),
    }
}
