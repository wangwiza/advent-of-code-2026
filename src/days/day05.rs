use std::collections::{HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let mut chars = input.trim().chars();
    chars.next();
    chars.next_back();

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((0,0));

    while let Some((value, depth)) = queue.pop_front() {
        if depth >= 3 {
            seen.insert(value);
            continue
        }
        if seen.insert(value) {
            for button in chars.as_str().split("] [") {
                let new_value = match button {
                    s if s.parse::<u32>().is_ok() => {
                        value*10u32.pow(s.len() as u32)+button.parse::<u32>().expect("invalid A")
                    },
                    s if s.starts_with("*") => {
                        value*(s[1..].parse::<u32>().expect("bad multiplier"))
                    },
                    s if s.starts_with("/") => {
                        value/(s[1..].parse::<u32>().expect("bad divider"))
                    },
                    s if s.contains("->") => {
                        s.split_once("->").map(|(from,to)| {
                            value.to_string()
                                .replace(from, to)
                                .parse::<u32>()
                                .expect("bad ->")
                        }).unwrap()
                    },
                    "oct" => format!("{value:o}").parse().expect("bad octal"),
                    "bksp" => value / 10,
                    _ => panic!("unknown button"),
                };
                queue.push_back((new_value, depth+1));
            }
        }
    }
    seen.into_iter().sum::<u32>().to_string()
}

pub fn part2(input: &str) -> String {
    let mut chars = input.trim().chars();
    chars.next();
    chars.next_back();

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        if value.to_string().len() <= 4 && seen.insert(value) {
            for button in chars.as_str().split("] [") {
                let new_value = match button {
                    s if s.parse::<u32>().is_ok() => {
                        value*10u32.pow(s.len() as u32)+button.parse::<u32>().expect("invalid A")
                    },
                    s if s.starts_with("*") => {
                        value*(s[1..].parse::<u32>().expect("bad multiplier"))
                    },
                    s if s.starts_with("/") => {
                        value/(s[1..].parse::<u32>().expect("bad divider"))
                    },
                    s if s.contains("->") => {
                        s.split_once("->").map(|(from,to)| {
                            value.to_string()
                                .replace(from, to)
                                .parse::<u32>()
                                .expect("bad ->")
                        }).unwrap()
                    },
                    "oct" => format!("{value:o}").parse().expect("bad octal"),
                    "bksp" => value / 10,
                    _ => panic!("unknown button"),
                };
                queue.push_back(new_value);
            }
        }
    }
    seen.into_iter().sum::<u32>().to_string()
}

