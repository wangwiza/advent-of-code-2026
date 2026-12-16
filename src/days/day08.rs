pub fn part1(input: &str) -> String {
    let args: Vec<&str> = input
        .lines()
        .map(|line| line.trim().split_once(": ").unwrap().1)
        .collect();

    let mut seed: Vec<u8> = args[0].bytes().collect();
    let start: usize = args[1].parse::<usize>().expect("invalid start")-1;
    let length: usize = args[2].parse().expect("invalid length");
    let mut i: usize = 0;

    while seed.len() < start + length {
        let chunk: Vec<u8> = seed[i..i+i+1].to_vec(); 
        seed.extend(chunk.iter().rev());
        i += 1; 
    }
    str::from_utf8(&seed[start..start+length]).unwrap().to_string()
}

pub fn part2(input: &str) -> String {
    unimplemented!();
}
