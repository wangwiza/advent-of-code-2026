use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let graph = build_graph(input);
    graph
        .keys()
        // calculate total distances for each source
        .map(|&source| {
            let dist = bfs(&graph, source);
            let total_distance: usize = dist.values().sum();
            // println!("{source} {total_distance}");
            (source, total_distance)
        })
        .min_by_key(|&(_, total_distance)| total_distance)
        .unwrap()
        .0
        .to_string()
}

pub fn part2(input: &str) -> String {
    let graph = build_graph(input);

    // A: any corner. B: nearest other corner (=> adjacent).
    let a = graph
        .iter()
        .find(|(_, nbrs)| nbrs.len() == 2)
        .map(|(&id, _)| id)
        .unwrap();
    let da = bfs(&graph, a);
    let b = graph
        .keys()
        .copied()
        .filter(|&id| id != a && graph[&id].len() == 2)
        .min_by_key(|&id| da[&id])
        .unwrap();

    let w = da[&b] as i64 + 1; // square => h = w
    let db = bfs(&graph, b);

    // local (r,c) on demand, only for the ids we need
    let local = |id: u32| -> (i64, i64) {
        let dva = da[&id] as i64;
        let dvb = db[&id] as i64;
        let c = (dva - dvb + w - 1) / 2;
        (dva - c, c)
    };
    let locals = [local(1), local(2), local(3), local(2026)]; // [0..2]=anchors, [3]=target
    let world = [(47i64, 30i64), (29, 59), (56, 35)];

    for k in 0..8 {
        let (r1, c1) = locals[0];
        let (a1, b1) = symmetry(k, r1, c1, w);
        let (t0, t1) = (world[0].0 - a1, world[0].1 - b1);

        let consistent = (0..3).all(|i| {
            let (a, b) = symmetry(k, locals[i].0, locals[i].1, w);
            (a + t0, b + t1) == world[i]
        });
        if consistent {
            let (a, b) = symmetry(k, locals[3].0, locals[3].1, w);
            return format!("{},{}", a + t0, b + t1);
        }
    }
    panic!("no orientation matches the three anchors");
}

fn build_graph(input: &str) -> HashMap<u32, Vec<u32>> {
    input
        .lines()
        // process line into u32 args
        .map(|line| {
            // process line into args
            let (from, tos) = line.split_once("-").unwrap();
            let from = from.parse::<u32>().unwrap();
            let tos = tos.split(",").map(|s| s.parse::<u32>().unwrap());
            (from, tos)
        })
        // build adjacency lists
        .fold(HashMap::<u32, Vec<u32>>::new(), |mut graph, (from, tos)| {
            for to in tos {
                graph.entry(to).or_default().push(from);
                graph.entry(from).or_default().push(to);
            }
            graph
        })
}

fn bfs(graph: &HashMap<u32, Vec<u32>>, start: u32) -> HashMap<u32, usize> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &neighbour in &graph[&node] {
            if !dist.contains_key(&neighbour) {
                dist.insert(neighbour, d + 1);
                queue.push_back(neighbour);
            }
        }
    }
    dist
}

fn symmetry(k: usize, r: i64, c: i64, size: i64) -> (i64, i64) {
    let n = size - 1; // h == w == size           
    match k {
        0 => (r, c),
        1 => (r, n - c),
        2 => (n - r, c),
        3 => (n - r, n - c),
        4 => (c, r),
        5 => (c, n - r),
        6 => (n - c, r),
        7 => (n - c, n - r),
        _ => unreachable!(),
    }
}
