use std::collections::{HashMap, HashSet};

const INPUT_STR: &'static str = include_str!("../input.txt");

type Graph = HashMap<u16, HashSet<u16>>;

fn main() {
    let graph = parse_input();
    println!("{}", part_one(&graph));
    println!("{}", part_two(&graph));
}

fn part_one(graph: &Graph) -> u16 {
    // Start at a corner.
    let mut node = graph.iter().find(|(_, edges)| edges.len() == 2).unwrap().0;
    let mut visited = HashSet::new();

    // Walk diagonally to the center.
    for _ in 0..graph.len().isqrt() / 2 {
        visited.insert(node);

        // Find the two neighbors which haven't been visited.
        let mut unvisited_neighbors = [&0; 2];
        let mut i = 0;
        for edge in &graph[node] {
            if !visited.contains(edge) {
                unvisited_neighbors[i] = edge;
                visited.insert(edge);
                i += 1;
            }
        }

        // Find the unvisited common node which the two neighbors share.
        node = graph[unvisited_neighbors[0]]
            .iter()
            .find(|edge| graph[unvisited_neighbors[1]].contains(edge) && !visited.contains(edge))
            .unwrap();
    }

    *node
}

fn part_two(graph: &Graph) -> u32 {
    // // Build the grid.

    // let mut grid = Vec::new();
    // grid.resize_with(graph.len().isqrt(), || {
    //     let mut row = Vec::new();
    //     row.resize(graph.len().isqrt(), 0);
    //     row
    // });

    // // Start at a corner.
    // let mut node = *graph.iter().find(|(_, edges)| edges.len() == 2).unwrap().0;
    // let mut visited = HashSet::new();

    // let mut nodes = VecDeque::from([([0, 0], node)]);
    // while let Some((coord, node)) = nodes.pop_front() {
    //     grid[coord[1]][coord[0]] = node;
    // }

    0
}

fn parse_input() -> Graph {
    let mut graph = Graph::new();
    for line in INPUT_STR.lines() {
        let (node, edges) = line.split_once('-').unwrap();
        let node = node.parse().unwrap();
        for edge in edges.split(',') {
            let edge = edge.parse().unwrap();
            graph.entry(node).or_default().insert(edge);
            graph.entry(edge).or_default().insert(node);
        }
    }
    graph
}
