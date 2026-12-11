use std::collections::{HashMap, VecDeque};

pub fn part1(input: &str) -> String {
    input.lines().map(|line| {
        // process line into args
        let (from, tos) = line.split_once("-").unwrap();
        let from = from.parse::<u32>().unwrap();
        let tos = tos.split(",").map(|s| s.parse::<u32>().unwrap());
        (from, tos)
    }).fold(HashMap::<u32, HashMap<u32,u32>>::new(), |mut shortest, (from, tos)| {
        // calculate shortest distances
        let mut queue = VecDeque::new();
        queue.extend(tos.map(|to| (to, 1)));

        while let Some((to, distance)) = queue.pop_front() {
            shortest.entry(from).or_default();
            shortest.entry(to).or_default();
            // update shortest distance two-way
            shortest.entry(from).or_default().entry(to).and_modify(|cur| {
                if distance < *cur {
                    *cur = distance
                }
            }).or_insert(distance);
            shortest.entry(to).or_default().entry(from).and_modify(|cur| {
                if distance < *cur {
                    *cur = distance;

                }
            }).or_insert(distance);
            // if updated shortest from-to distance
            // also update to's neighbours
            queue.extend(shortest.get(&to).unwrap().iter().map(|(k,v)| (*k, v+distance)));



        }

        shortest
    })
    // find most central node
    .iter()
        .map(|(source, edges)| (source, edges.values().sum::<u32>()))
        .min_by_key(|(_, total)| *total)
        .map(|(source,_)| source)
        .unwrap().to_string()
}

pub fn part2(input: &str) -> String {
    unimplemented!()
}

