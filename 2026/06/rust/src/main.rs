use petgraph::algo::dijkstra;
//use petgraph::dot::Dot;
use petgraph::prelude::*;
//use std::fs::File;
//use std::io::Write;

#[allow(unused)]
fn find_graph_center<'a>(g: &UnGraphMap<&'a str, i32>) -> Option<&'a str> {
    let nodes: Vec<&str> = g.nodes().collect();
    if nodes.is_empty() {
        return None;
    }
    let mut min_eccentricity = i32::MAX;
    let mut center_node = None;
    for &u in &nodes {
        // A dijkstra GraphMap esetén is működik
        let distances = dijkstra(g, u, None, |(_u, _v, weight)| *weight);
        let max_dist = distances.values().cloned().max().unwrap_or(0);
        if max_dist < min_eccentricity {
            min_eccentricity = max_dist;
            center_node = Some(u);
        }
    }
    center_node
}

fn main() {
    let mut g = UnGraphMap::<&str, i32>::new();
    let input = include_str!("../../input.txt");
    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let a = g.add_node(from);
        for i in to.split(',') {
            let b = g.add_node(i);
            g.add_edge(a, b, 1);
        }
    }

    // Kiírja a DOT formátumot, amit a Graphviz lefordít képpé
    //let dot_output = format!("{:?}", Dot::new(&g));
    //println!("{:?}", dot_output);
    //let mut file = File::create("graph.dot").unwrap();
    //file.write_all(dot_output.as_bytes()).unwrap();
    //let center_node = find_graph_center(&g).unwrap();
    //println!("{center_node}");
    let goal = "2026";
    //let goal = "7";
    let nodes = [("1", 47, 30), ("2", 29, 59), ("3", 56, 35)];
    //let nodes = [("1", 11, 20), ("2", 10, 22), ("3", 12, 20)];
    for (n, x, y) in nodes {
        let distances = dijkstra(&g, n, Some(goal), |(_u, _v, weight)| *weight);
        let v = distances.get(goal).unwrap();
        println!("{x},{y}: manhattan dist: {v}");
    }
}
