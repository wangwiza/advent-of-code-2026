use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Expression<'a> {
    At(i64, i64),
    Move((i64, i64), &'a str),
    Between(&'a str, &'a str),
}

pub fn part1(input: &str) -> String {
    solve(input, "SHOVEL")
}

pub fn part2(input: &str) -> String {
    solve(input, "X")
}

fn solve(input: &str, target: &str) -> String {
    let mut expressions = input.lines().fold(HashMap::new(), |mut map, line| {
        let args: Vec<&str> = line.split_whitespace().collect();

        // parse line into Expression
        let exp = match &args {
            s if s.contains(&"at") => {
                let (x, y) = args[3].split_once(",").unwrap();
                let x = x.parse::<i64>().expect("bad at x");
                let y = y.parse::<i64>().expect("bad at y");
                Expression::At(x, y)
            }
            s if s.contains(&"from") => {
                let (x, y) = args[2].split_once(",").unwrap();
                let x = x.parse::<i64>().expect("bad at x");
                let y = y.parse::<i64>().expect("bad at y");
                Expression::Move((x, y), args[4])
            }
            s if s.contains(&"between") => Expression::Between(args[3], args[5]),
            _ => unreachable!(),
        };
        map.insert(args[0], exp);
        map
    });

    // DFS
    let mut stack = Vec::new();
    stack.push(target);

    while let Some(location) = stack.pop() {
        match expressions[location] {
            Expression::Move((dx, dy), start) => {
                let Expression::At(sx, sy) = expressions[start] else {
                    stack.push(location);
                    stack.push(start);
                    continue;
                };
                expressions.insert(location, Expression::At(sx + dx, sy + dy));
            }
            Expression::Between(var1, var2) => match (expressions[var1], expressions[var2]) {
                (Expression::At(x1, y1), Expression::At(x2, y2)) => {
                    expressions.insert(location, Expression::At((x1 + x2) / 2, (y1 + y2) / 2));
                }
                (Expression::At(_, _), _) => {
                    stack.push(location);
                    stack.push(var2);
                }
                (_, Expression::At(_, _)) => {
                    stack.push(location);
                    stack.push(var1);
                }
                _ => {
                    stack.push(location);
                    stack.push(var1);
                    stack.push(var2);
                }
            },
            _ => unreachable!(),
        }
    }

    let Expression::At(x, y) = expressions[target] else {
        panic!("uh oh... couldn't resolve {target}...");
    };
    format!("{x},{y}")

}
