use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let graph = input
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
        });

    graph
        .keys()
        // calculate total distances for each source
        .map(|&source| {
            let mut seen = HashSet::new();
            let mut queue = VecDeque::new();
            let mut total_distance: u32 = 0;

            queue.push_back((source, 0));

            while let Some((node, distance)) = queue.pop_front() {
                if seen.insert(node) {
                    total_distance += distance;
                    for &neighbour in &graph[&node] {
                        queue.push_back((neighbour, distance + 1));
                    }
                }
            }
            // println!("{source} {total_distance}");
            (source, total_distance)
        })
        .min_by_key(|&(_, total_distance)| total_distance)
        .unwrap()
        .0
        .to_string()
}

pub fn part2(input: &str) -> String {
    let adj = input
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
        });

    // build local plane
    let size = adj.len();
    
    todo!();
}
