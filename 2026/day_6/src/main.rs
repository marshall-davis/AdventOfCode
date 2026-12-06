use petgraph::graph::{UnGraph, Graph, NodeIndex};
use petgraph::algo::dijkstra;
use petgraph::Undirected;
use std::fs::File;
use std::io::{BufReader, BufRead};

fn main() {
    let mut edges:Vec<(u32, u32)> = Vec::new();
    BufReader::new(File::open("./input.txt").expect("file not found."))
        .lines()
        .for_each(|line| {
            let line = line.expect("error reading line");
            let (node, neighbors) = line.split_once('-').expect("Unconnected node detected.");
            neighbors.split(',').collect::<Vec<&str>>().iter().for_each(|neighbor| {
                edges.push((node.parse().expect("Node was not an index."), neighbor.parse::<u32>().expect("Neighbor was not a node index.")));
            });
        });
    let graph = UnGraph::<u32, ()>::from_edges(edges);
    let center = find_center_node(&graph);
    println!("{:?}", center);
}

// More or less stolen here, I knew what to ask but wasn't sure how
// this would be done in Rust.
fn find_center_node<N, E>(graph: &Graph<N, E, Undirected>) -> Option<NodeIndex> {
    let mut best_node = None;
    let mut min_max_distance = i32::MAX;

    // 1. Loop through every node in the graph
    for node in graph.node_indices() {
        if graph.neighbors(node).next().is_none() {
            continue;
        }
        // 2. Find the shortest path from this node to all other nodes
        // (Using a static weight of 1 per edge for an unweighted graph)
        let distances = dijkstra(graph, node, None, |_| 1i32);

        // 3. Find the eccentricity (the maximum distance to the furthest node)
        if let Some(&eccentricity) = distances.values().max() {
            // 4. Track the node with the smallest maximum distance (the center)
            if eccentricity < min_max_distance {
                min_max_distance = eccentricity;
                best_node = Some(node);
            }
        }
    }

    best_node
}