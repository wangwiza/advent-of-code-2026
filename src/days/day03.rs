pub fn part1(input: &str) -> String {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut ans: u32 = 0;
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] == b'#' {
                ans += count_squares_at(i, j, &grid);
            }
        }
    }
    ans.to_string()
}

pub fn part2(input: &str) -> String {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut ans: u32 = 0;
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] == b'#' {
                ans += count_rotated_squares_at(i, j, &grid);
            }
        }
    }
    ans.to_string()
}

// count squares that have top left at (x, y)
fn count_squares_at(x: usize, y: usize, grid: &[&[u8]]) -> u32 {
    let mut count: u32 = 0;
    for j in (y+1)..grid[0].len() {
        if grid[x][j] == b'#' // top right
            && x+(j-y) < grid.len() && grid[x+(j-y)][y] == b'#' // bottom right
                && grid[x+(j-y)][j] == b'#' // bottom left
        {
            count += 1;
        }
    }
    count
}

fn count_rotated_squares_at(x: usize, y: usize, grid: &[&[u8]]) -> u32 {
    let mut count: u32 = 0;
    for i in x..grid.len() {
        for j in (y+1)..grid[0].len() {
            let dx = i-x;
            let dy = j-y;
            if grid[i][j] == b'#' // right/down from (x,y)
                && i+dy < grid.len() && y >= dx // boundary checks
                    && grid[i+dy][j-dx] == b'#' // opp corner
                    && grid[x+dy][y-dx] == b'#' // left/down from (x,y)
            {
                count += 1;
            }
        }
    }
    count
}

