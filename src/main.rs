use std::env;
use std::fs;

mod days;

fn main() {
    
    let args: Vec<String> = env::args().collect();
    let day: u32 = args[1].parse().expect("couldn't parse day");
    let part: u32 = args[2].parse().expect("couldn't parse part");
    let input = fs::read_to_string(
      format!("inputs/day{:02}.txt", day)  
    ).expect("couldn't read input");

    let result = match (day, part) {
        (1, 1) => days::day01::part1(&input),
        _ => "goofy aah".to_string()
    };

    println!("Day {day}, Part {part}: {result}");
}
