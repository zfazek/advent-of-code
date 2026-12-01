use std::{cmp::Reverse, collections::BTreeMap};

fn main() {
    let mut m: BTreeMap<i64, i64> = BTreeMap::new();
    let input = include_str!("../../inputa.txt");
    for n in input.lines().map(|n| n.parse::<i64>().unwrap()) {
        *m.entry(n).or_default() += 1;
    }
    let mut sorted: Vec<_> = m.into_iter().collect();
    sorted.sort_by_key(|a| Reverse(a.1));
    let part1: i64 = sorted.iter().take(3).map(|&(k, _)| k).product();
    let part2: i64 = sorted.iter().rev().take(3).map(|&(k, _)| k).product();
    println!("{part1}\n{part2}");
}
