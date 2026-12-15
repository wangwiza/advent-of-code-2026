use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Expression<'a> {
    At(i64, i64),
    Move((i64, i64), &'a str),
    Between(&'a str, &'a str),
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

struct Equation<'a> {
    coefficients: Vec<(&'a str, i64)>,
    rhs: (i64, i64),
}

pub fn part1(input: &str) -> String {
    solve(input, "SHOVEL")
}

pub fn part2(input: &str) -> String {
    // process line into equation
    let equations = input.lines().map(line_to_equation);
    // fold lines one by one into basis
    let basis = equations.fold(HashMap::new(), |mut basis, equation| {
        let mut equation = equation;

        // reduce/simplify equation with basis
        loop {
            let Some(pivot) = equation
                .coefficients
                .iter()
                .map(|&(name, _)| name)
                .find(|name| basis.contains_key(name))
            else {
                break;
            };
            equation = reduce(&equation, pivot, &basis[pivot]);
        }

        // dependent row, completely covered by basis
        if equation.coefficients.is_empty() {
            return basis;
        }

        // independent row, new basis equation
        let pivot = equation
            .coefficients
            .iter()
            .map(|&(k, _)| k)
            .find(|&name| name != "X" && !basis.contains_key(name))
            .or(Some(&"X"))
            .unwrap();

        basis.insert(pivot, equation);
        basis
    });
    let equation = &basis["X"];
    let coefficient = coefficient_of(&equation.coefficients, "X");
    format!(
        "{},{}",
        equation.rhs.0 / coefficient,
        equation.rhs.1 / coefficient
    )
}

fn line_to_equation<'a>(line: &'a str) -> Equation<'a> {
    let args: Vec<&str> = line.split_whitespace().collect();
    match &args {
        s if s.contains(&"at") => {
            let (x, y) = args[3].split_once(",").unwrap();
            let x = x.parse::<i64>().expect("bad at x");
            let y = y.parse::<i64>().expect("bad at y");
            Equation {
                // A = (x,y)
                coefficients: vec![(args[0], 1)],
                rhs: (x, y),
            }
        }
        s if s.contains(&"from") => {
            let (x, y) = args[2].split_once(",").unwrap();
            let x = x.parse::<i64>().expect("bad at x");
            let y = y.parse::<i64>().expect("bad at y");
            // A = B + (x,y) -> A - B = (x,y)
            let mut coeffs = vec![(args[0], 1), (args[4], -1)];
            coeffs.sort();
            Equation {
                coefficients: coeffs,
                rhs: (x, y),
            }
        }
        s if s.contains(&"between") => {
            // A = 1/2 B + 1/2 C -> 2A - B - C = 0
            let mut coeffs = vec![(args[0], 2), (args[3], -1), (args[5], -1)];
            coeffs.sort();
            Equation {
                coefficients: coeffs,
                rhs: (0, 0),
            }
        }
        _ => unreachable!(),
    }
}

fn coefficient_of(coefficients: &[(&str, i64)], name: &str) -> i64 {
    *coefficients
        .iter()
        .find(|(k, _)| *k == name)
        .map(|(_, coeff)| coeff)
        .or(Some(&0))
        .unwrap()
}

fn reduce<'a>(equation: &Equation<'a>, pivot: &str, pivot_equation: &Equation<'a>) -> Equation<'a> {
    let a = coefficient_of(&equation.coefficients, pivot);
    let b = coefficient_of(&pivot_equation.coefficients, pivot);
    let g = signed_gcd(a, b);
    let (m1, m2) = (b / g, a / g);
    let coefficients = merge(&equation.coefficients, m1, &pivot_equation.coefficients, m2);
    let rhs = (
        m1 * equation.rhs.0 - m2 * pivot_equation.rhs.0,
        m1 * equation.rhs.1 - m2 * pivot_equation.rhs.1,
    );
    normalize(Equation { coefficients, rhs })
}

fn normalize<'a>(mut equation: Equation<'a>) -> Equation<'a> {
    equation.coefficients.retain(|&(_, c)| c != 0);
    let mut g = 0;
    // gcd of all terms in the equation
    for &(_, c) in &equation.coefficients {
        g = signed_gcd(g, c);
    }
    g = signed_gcd(g, equation.rhs.0);
    g = signed_gcd(g, equation.rhs.1);
    // can simplify the terms by factor of g
    if g > 1 {
        for (_, c) in &mut equation.coefficients {
            *c /= g;
        }
        equation.rhs.0 /= g;
        equation.rhs.1 /= g;
    }
    equation
}

// from Wikipedia
fn gcd(mut u: u64, mut v: u64) -> u64 {
    // Base cases: gcd(n, 0) = gcd(0, n) = n
    if u == 0 {
        return v;
    } else if v == 0 {
        return u;
    }
    // Using identities 2 and 3:
    // gcd(2ⁱ u, 2ʲ v) = 2ᵏ gcd(u, v) with u, v odd and k = min(i, j)
    // 2ᵏ is the greatest power of two that divides both 2ⁱ u and 2ʲ v
    let i = u.trailing_zeros();
    u >>= i;
    let j = v.trailing_zeros();
    v >>= j;
    let k = i.min(j);
    loop {
        // u and v are odd at the start of the loop
        debug_assert!(u % 2 == 1, "u = {} should be odd", u);
        debug_assert!(v % 2 == 1, "v = {} should be odd", v);
        // Swap if necessary so u ≤ v
        if u > v {
            (u, v) = (v, u);
        }
        // Identity 4: gcd(u, v) = gcd(u, v-u) as u ≤ v and u, v are both odd
        v -= u;
        // v is now even
        if v == 0 {
            // Identity 1: gcd(u, 0) = u
            return u << k;
        }
        // Identity 3: gcd(u, 2ʲ v) = gcd(u, v) as u is odd
        v >>= v.trailing_zeros();
    }
}

/// Computes the GCD of two signed 64-bit integers
/// The result is unsigned and not always representable as i64: gcd(i64::MIN, i64::MIN) == 1 << 63
pub fn signed_gcd(u: i64, v: i64) -> i64 {
    gcd(u.unsigned_abs(), v.unsigned_abs()) as i64
}

fn merge<'a>(a: &[(&'a str, i64)], m1: i64, b: &[(&'a str, i64)], m2: i64) -> Vec<(&'a str, i64)> {
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            // term in A has no match in B
            Ordering::Less => {
                out.push((a[i].0, a[i].1 * m1));
                i += 1;
            }
            // term in B has no match in A
            Ordering::Greater => {
                out.push((b[j].0, -b[j].1 * m2));
                j += 1;
            }
            // term in both A and B, do diff
            Ordering::Equal => {
                let c = a[i].1 * m1 - b[j].1 * m2;
                if c != 0 {
                    out.push((a[i].0, c));
                }
                i += 1;
                j += 1;
            }
        }
    }
    out.extend(a[i..].iter().map(|&(k, v)| (k, v * m1)));
    out.extend(b[j..].iter().map(|&(k, v)| (k, -v * m2)));
    out
}
