use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let mut count: HashMap<u32, u32> = HashMap::new();
    for id in input.split_whitespace() {
        *count.entry(id.parse().expect("id in input not number")).or_insert(0) += 1;
    }
    let mut count_vec: Vec<_> = count.iter().collect();
    count_vec.sort_by(|a, b| a.1.cmp(b.1));
    count_vec.reverse();

    let ans = count_vec[0].0*count_vec[1].0*count_vec[2].0;
    ans.to_string()
}

pub fn part2(input: &str) -> String {
    let mut count: HashMap<u32, u32> = HashMap::new();
    for id in input.split_whitespace() {
        *count.entry(id.parse().expect("id in input not number")).or_insert(0) += 1;
    }
    let mut count_vec: Vec<_> = count.iter().collect();
    count_vec.sort_by(|a, b| a.1.cmp(b.1));

    let ans = count_vec[0].0*count_vec[1].0*count_vec[2].0;
    ans.to_string()
}
