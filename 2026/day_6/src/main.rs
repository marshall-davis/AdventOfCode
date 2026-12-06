use std::collections::HashMap;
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
    let coords = grid_coords(&graph);
    let g = [coords[&1], coords[&2], coords[&3]];
    let p = [(47, 30), (29, 59), (56, 35)];
    println!("Part 2: {:?}", place(g, p, coords[&2026]));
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

/// Unfold the graph into (x, y) grid coordinates, keyed by light ID.
fn grid_coords(graph: &UnGraph<u32, ()>) -> HashMap<usize, (i64, i64)> {
    // Corners are the only nodes with exactly 2 edges.
    let corners: Vec<NodeIndex> = graph
        .node_indices()
        .filter(|&n| graph.neighbors(n).count() == 2)
        .collect();

    // Corner A sits at (0, 0).
    let a = corners[0];
    let from_a = dijkstra(graph, a, None, |_| 1i64);

    // The farthest node from A is the opposite corner, 2*side hops away.
    let side = *from_a.values().max().unwrap() / 2;

    // Corner B is a neighboring corner, `side` hops from A; it sits at (side, 0).
    let b = *corners.iter().find(|&&c| from_a[&c] == side).unwrap();
    let from_b = dijkstra(graph, b, None, |_| 1i64);

    // dist to A = x + y
    // dist to B = (side - x) + y
    // => x = (dA - dB + side) / 2,  y = dA - x
    from_a
        .iter()
        .map(|(&node, &da)| {
            let db = from_b[&node];
            let x = (da - db + side) / 2;
            (node.index(), (x, da - x))
        })
        .collect()
}

// This one I am not sure that I fully understand. It's ab Affine transformation.
/// g: grid coords of nodes 1, 2, 3
/// p: real coords of nodes 1, 2, 3
/// q: grid coord of the nodes to place
fn place(g: [(i64, i64); 3], p: [(i64, i64); 3], q: (i64, i64)) -> (i64, i64) {
    let (g1, g2, g3) = (g[0], g[1], g[2]);
    let (ax, ay) = (g2.0 - g1.0, g2.1 - g1.1); // edge 1→2
    let (bx, by) = (g3.0 - g1.0, g3.1 - g1.1); // edge 1→3
    let (vx, vy) = (q.0 - g1.0, q.1 - g1.1);   // 1→q

    // Twice the signed triangle area. Zero means nodes 1, 2, 3 are in a line.
    let d = ax * by - bx * ay;
    assert!(d != 0, "nodes 1, 2, 3 are collinear");

    // Barycentric weights, each multiplied by d so they stay integers
    // (Cramer's rule). The real weights are l1/d, l2/d, l3/d and sum to 1.
    let l2 = vx * by - bx * vy;
    let l3 = ax * vy - vx * ay;
    let l1 = d - l2 - l3;

    // Apply the same weights to the real positions.
    let nx = l1 * p[0].0 + l2 * p[1].0 + l3 * p[2].0;
    let ny = l1 * p[0].1 + l2 * p[1].1 + l3 * p[2].1;
    assert!(nx % d == 0 && ny % d == 0, "non-integer result: unfolding is off");
    (nx / d, ny / d)
}