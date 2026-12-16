use std::env;
use std::fs;

mod days;

fn main() {
    
    let args: Vec<String> = env::args().collect();
    let day: u32 = args[1].parse().expect("couldn't parse day");
    let part: u32 = args[2].parse().expect("couldn't parse part");
    let input = fs::read_to_string(format!("inputs/day{day:02}.txt"))
        .expect("couldn't read input");

    let result = match (day, part) {
        (1, 1) => days::day01::part1(&input),
        (1, 2) => days::day01::part2(&input),
        (2, 1) => days::day02::part1(&input),
        (2, 2) => days::day02::part2(&input),
        (3, 1) => days::day03::part1(&input),
        (3, 2) => days::day03::part2(&input),
        (4, 1) => days::day04::part1(&input),
        (4, 2) => days::day04::part2(&input),
        (5, 1) => days::day05::part1(&input),
        (5, 2) => days::day05::part2(&input),
        (6, 1) => days::day06::part1(&input),
        (6, 2) => days::day06::part2(&input),
        (7, 1) => days::day07::part1(&input),
        (7, 2) => days::day07::part2(&input),
        (8, 1) => days::day08::part1(&input),
        (8, 2) => days::day08::part2(&input),
       _ => panic!("unsupported day/part"),
    };

    println!("Day {day}, Part {part}: {result}");
}
