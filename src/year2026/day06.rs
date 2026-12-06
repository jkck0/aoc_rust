use std::{
    collections::{HashMap, VecDeque},
    ops::Deref,
};

#[derive(Debug, PartialEq, Eq)]
pub struct LightGraph {
    lights: HashMap<u32, Vec<u32>>,
}

impl LightGraph {
    pub fn new() -> Self {
        Self {
            lights: HashMap::new(),
        }
    }

    pub fn add_light(&mut self, id: u32, connections: Vec<u32>) {
        self.lights
            .entry(id)
            .or_default()
            .extend_from_slice(&connections);

        // Light connections are not directional
        for conn in connections {
            self.lights.entry(conn).or_default().push(id);
        }
    }

    pub fn get(&self, id: u32) -> Option<&[u32]> {
        self.lights.get(&id).map(|v| Deref::deref(v))
    }

    pub fn lights(&self) -> impl Iterator<Item = (u32, &[u32])> {
        self.lights
            .iter()
            .map(|(id, connections)| (*id, Deref::deref(connections)))
    }
}

pub fn parse(input: &str) -> LightGraph {
    let mut graph = LightGraph::new();
    for (id, connections) in input.lines().map(|l| {
        let (id_str, rest) = l.split_once("-").unwrap();
        let connections = rest.split(",").map(|id| id.parse().unwrap()).collect();
        (id_str.parse().unwrap(), connections)
    }) {
        graph.add_light(id, connections);
    }

    graph
}

pub fn part1(lights: &LightGraph) -> u32 {
    // Find the corners of the grid (the lights with 2 connections)
    let corners = lights
        .lights()
        .filter_map(|(id, conns)| if conns.len() == 2 { Some(id) } else { None });

    let mut cur_lights = VecDeque::from_iter(corners.enumerate());

    // Map from light id -> bitset of which corners have visited this light
    let mut seen: HashMap<u32, u8> = HashMap::new();
    while let Some((start, light)) = cur_lights.pop_front() {
        let entry = seen.entry(light).or_default();
        let mask = 1 << start;

        // If this light has been visited from
        // the given corner before, skip it.
        if *entry & mask != 0 {
            continue;
        }

        *entry |= mask;
        // If the light has been visited by a journey
        // beginning at each corner, then it must be the centre
        if *entry == 0b1111 {
            return light;
        }

        cur_lights.extend(lights.get(light).unwrap().iter().map(|id| (start, *id)));
    }

    unreachable!();
}

pub fn part2(lights: &LightGraph) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_parse() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

        assert!(graph_equal(
            &parse(input),
            &LightGraph {
                lights: HashMap::from([
                    (4, vec![1, 9]),
                    (9, vec![4, 6, 2]),
                    (2, vec![5, 9]),
                    (1, vec![4, 6, 3]),
                    (6, vec![9, 1, 5, 8]),
                    (5, vec![2, 6, 7]),
                    (3, vec![1, 8]),
                    (8, vec![6, 3, 7]),
                    (7, vec![5, 8])
                ])
            }
        ));
    }

    fn graph_equal(a: &LightGraph, b: &LightGraph) -> bool {
        if a.lights.keys().collect::<HashSet<_>>() != b.lights.keys().collect::<HashSet<_>>() {
            return false;
        }

        for (light, a_connections) in &a.lights {
            let b_connections = b.lights.get(&light).unwrap();
            if a_connections.iter().collect::<HashSet<_>>()
                != b_connections.iter().collect::<HashSet<_>>()
            {
                return false;
            }
        }

        true
    }

    #[test]
    fn test_part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

        assert_eq!(part1(&parse(input)), 6);
    }
}
