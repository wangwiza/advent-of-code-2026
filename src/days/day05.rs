use std::collections::{HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let buttons: Vec<&str> = input.trim()
        .split("] [")
        .map(|s| s.trim_start_matches('[').trim_end_matches(']'))
        .collect();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((0,0));

    while let Some((value, depth)) = queue.pop_front() {
        if depth >= 3 {
            seen.insert(value);
            continue
        }
        if seen.insert(value) {
            for button in &buttons {
                let new_value = press(value, button); 
                queue.push_back((new_value, depth+1));
            }
        }
    }
    seen.into_iter().sum::<u32>().to_string()
}

pub fn part2(input: &str) -> String {
    let buttons: Vec<&str> = input.trim()
        .split("] [")
        .map(|s| s.trim_start_matches('[').trim_end_matches(']'))
        .collect();

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        if value.to_string().len() <= 4 && seen.insert(value) {
            for button in &buttons {
                let new_value = press(value, button);
                queue.push_back(new_value);
            }
        }
    }
    seen.into_iter().sum::<u32>().to_string()
}

fn press(value: u32, button: &str) -> u32 {
    match button {
        s if s.parse::<u32>().is_ok() => {
            let n = button.parse::<u32>().expect("invalid A");
            value*10u32.pow(s.len() as u32) + n
        },
        s if let Some(n) = s.strip_prefix('*') => {
            value * n.parse::<u32>().expect("bad multiplier")
        },
        s if let Some(n) = s.strip_prefix('/') => {
            value / n.parse::<u32>().expect("bad divider")
        },
        s if let Some((from,to)) = s.split_once("->") => {
            value.to_string()
                .replace(from, to)
                .parse::<u32>()
                .expect("bad ->")
        },
        "oct" => format!("{value:o}").parse().expect("bad octal"),
        "bksp" => value / 10,
        _ => panic!("unknown button"),
    }
}

