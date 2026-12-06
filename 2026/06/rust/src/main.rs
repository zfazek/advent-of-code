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
        let distances = dijkstra(g, u, None, |(_u, _v, weight)| *weight);
        let max_dist = distances.values().cloned().max().unwrap_or(0);
        if max_dist < min_eccentricity {
            min_eccentricity = max_dist;
            center_node = Some(u);
        }
    }
    center_node
}

fn find_nodes_with_two_edges<'a>(g: &UnGraphMap<&'a str, i32>) -> Vec<&'a str> {
    g.nodes()
        .filter(|&node| g.neighbors(node).count() == 2)
        .collect()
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
    //let goal = "7";
    //let nodes = [("1", 11, 20), ("2", 10, 22), ("3", 12, 20)];
    let goal = find_graph_center(&g).unwrap();
    println!("center: {goal}");
    let corners = find_nodes_with_two_edges(&g);
    println!("corners: {:?}", corners);
    let nodes = [("1", 47, 30), ("2", 29, 59), ("3", 56, 35)];
    for i in 0..corners.len() {
        for j in i + 1..corners.len() {
            let c = corners[i];
            let goal = corners[j];
            let distances = dijkstra(&g, c, Some(goal), |(_u, _v, weight)| *weight);
            let v = distances.get(goal).unwrap();
            println!("{c} -> {goal}: manhattan dist: {v}");
        }
    }
    for c in &corners {
        let distances = dijkstra(&g, *c, Some(goal), |(_u, _v, weight)| *weight);
        let v = distances.get(goal).unwrap();
        println!("{c} -> {goal}: manhattan dist: {v}");
    }
    let goal = "2026";
    for c in &corners {
        let distances = dijkstra(&g, *c, Some(goal), |(_u, _v, weight)| *weight);
        let v = distances.get(goal).unwrap();
        println!("{c} -> {goal}: manhattan dist: {v}");
    }
    for i in 0..corners.len() {
        let c = corners[i];
        for (n, _, _) in nodes {
            let distances = dijkstra(&g, n, Some(c), |(_u, _v, weight)| *weight);
            let v = distances.get(c).unwrap();
            println!("{n}->{c}: manhattan dist: {v}");
        }
    }
    for (n, x, y) in nodes {
        let distances = dijkstra(&g, n, Some(goal), |(_u, _v, weight)| *weight);
        let v = distances.get(goal).unwrap();
        println!("{n} coord: {x},{y}");
        println!("{n}->{goal}: manhattan dist: {v}");
    }
    println!("2026 coord?");
}
