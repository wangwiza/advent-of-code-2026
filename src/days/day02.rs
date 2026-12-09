pub fn part1(input: &str) -> String {
    input.trim().bytes()
        .fold((0u8, 0u32), |(cur, total), color| {
            let pos = match color {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => panic!("unexpected color: {color:?}")
            };
            let hop = if pos > cur {
                pos - cur
            } else {
                6 - cur + pos
            };
            (pos, total+u32::from(hop))
        }).1.to_string()
}

pub fn part2(input: &str) -> String {
    input.trim().bytes()
        .fold([0u32; 6], |mut counts, color| {
            let pos = match color {

                b'r' => 0,
                b'o' => 5,
                b'y' => 4,
                b'g' => 3,
                b'b' => 2,
                b'v' => 1,
                _ => panic!("unexpected color: {color:?}")
            };
            counts[pos] += 1;
            counts
        }).into_iter().fold((0u32, 0u32), |(sub, total), count| {
            // println!("{sub} {total} {count}");
            if count > 0 {
                (1, total+count*6-sub)
            } else {
                (sub+1, total)
            }
        }).1.to_string()
}
