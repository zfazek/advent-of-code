use std::collections::{BTreeSet, HashSet};

const MAX_PRESSES: usize = 3;
const MAX_LEN: usize = 4;

fn apply(num: &str, v: &str) -> String {
    let b = v.as_bytes();
    if v == "[oct]" {
        let n: usize = num.parse().unwrap();
        format!("{n:o}")
    } else if v == "[bksp]" {
        if num.len() == 1 {
            "0".to_string()
        } else {
            num[..num.len() - 1].to_string()
        }
    } else if b.len() == 3 {
        format!("{num}{}", b[1] as char)
    } else if b[1] == b'*' {
        let n: usize = num.parse().unwrap();
        (n * (b[2] - b'0') as usize).to_string()
    } else if b[1] == b'/' {
        let n: usize = num.parse().unwrap();
        (n / (b[2] - b'0') as usize).to_string()
    } else if b[2] == b'-' {
        num.replace(b[1] as char, &(b[4] as char).to_string())
    } else {
        num.to_string()
    }
}

/// Part 1: every value reachable with at most `MAX_PRESSES` presses.
fn part1(tokens: &[&str]) -> BTreeSet<usize> {
    let mut numbers = BTreeSet::new();
    collect("0", tokens, MAX_PRESSES, &mut numbers);
    numbers
}

fn collect(num: &str, tokens: &[&str], left: usize, numbers: &mut BTreeSet<usize>) {
    numbers.insert(num.parse().unwrap());
    if left == 0 {
        return;
    }
    for v in tokens {
        collect(&apply(num, v), tokens, left - 1, numbers);
    }
}

/// Part 2: records every value reachable with any number of presses.
fn part2(tokens: &[&str]) -> BTreeSet<usize> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack = vec!["0".to_string()];
    seen.insert("0".to_string());
    while let Some(num) = stack.pop() {
        for v in tokens {
            let next = apply(&num, v);
            // A press that would make the display longer than MAX_LEN does nothing.
            if next.len() <= MAX_LEN && seen.insert(next.clone()) {
                stack.push(next);
            }
        }
    }
    seen.iter().map(|s| s.parse().unwrap()).collect()
}

fn main() {
    let input = include_str!("../../input.txt");
    let tokens: Vec<&str> = input.split_whitespace().collect();

    println!("part1: {}", part1(&tokens).iter().sum::<usize>());
    println!("part2: {}", part2(&tokens).iter().sum::<usize>());
}
