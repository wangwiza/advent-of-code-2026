use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    input.lines().map(|barcode| min_instructions(barcode.as_bytes())).sum::<usize>().to_string()
}

pub fn part2(input: &str) -> String {
    min_instructions(&input.bytes().filter(|c| !c.is_ascii_whitespace()).collect::<Vec<u8>>()).to_string()
}

fn min_instructions(barcode: &[u8]) -> usize {
    let mut map: HashMap<usize, u8> = HashMap::new();
    'length: for l in 1..barcode.len() {
        map.clear();
        for i in 0..barcode.len() {
            if barcode[i] != b'?' && map.insert(i%l, barcode[i]).is_some_and(|v| v != barcode[i]) {
                continue 'length
            }
        }
        return l
    }
    barcode.len()
}


