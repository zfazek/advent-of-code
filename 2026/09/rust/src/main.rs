#![allow(clippy::needless_range_loop)]

use std::collections::BTreeMap;

type Dir = (i32, i32);

const UP: Dir = (-1, 0);
const DOWN: Dir = (1, 0);
const LEFT: Dir = (0, -1);
const RIGHT: Dir = (0, 1);

/// Each direction with the pipe characters that connect back to the current cell.
const DIRS: [(Dir, [char; 3]); 4] = [
    (UP, ['F', '7', '|']),
    (DOWN, ['L', 'J', '|']),
    (LEFT, ['F', 'L', '-']),
    (RIGHT, ['7', 'J', '-']),
];

fn main() {
    let input = include_str!("../../input.txt");
    let mut vv: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    while fill_one(&mut vv) {}
    // print(&vv);
    let mut sum = 0;
    let mut map = BTreeMap::new();
    map.insert('|', 2);
    map.insert('-', 3);
    map.insert('F', 5);
    map.insert('7', 7);
    map.insert('L', 11);
    map.insert('J', 13);
    for (i, v) in vv.iter().enumerate() {
        for (j, &c) in v.iter().enumerate() {
            if c != '.' && c != '#' {
                sum += (1 + i + j * 1000) * map.get(&c).unwrap();
            }
        }
    }
    println!("{sum}");
}

/// Fills the first blank cell whose neighbours force a pipe.
/// Returns true if a cell was changed.
fn fill_one(vv: &mut [Vec<char>]) -> bool {
    for i in 0..vv.len() {
        for j in 0..vv[i].len() {
            if vv[i][j] == '.' {
                let c = get_new_char(vv, i, j);
                if c != '.' {
                    vv[i][j] = c;
                    return true;
                }
            }
        }
    }
    false
}

fn _print(vv: &[Vec<char>]) {
    for i in vv {
        for j in i {
            print!("{j}");
        }
        println!();
    }
    println!();
}

/// Maps two connection directions (in `DIRS` order) to the pipe joining them.
fn pipe_for(d1: Dir, d2: Dir) -> char {
    match (d1, d2) {
        (UP, DOWN) => '|',
        (LEFT, RIGHT) => '-',
        (UP, LEFT) => 'J',
        (DOWN, LEFT) => '7',
        (UP, RIGHT) => 'L',
        (DOWN, RIGHT) => 'F',
        _ => '.',
    }
}

/// Directions from (i, j) whose neighbour connects toward the cell.
/// If `dots_count` is true, a `.` neighbour is also treated as available.
fn candidates(vv: &[Vec<char>], i: usize, j: usize, dots_count: bool) -> Vec<Dir> {
    let mut result = Vec::new();
    for &((di, dj), allowed_chars) in DIRS.iter() {
        let i1 = i as i32 + di;
        let j1 = j as i32 + dj;
        if i1 >= 0 && j1 >= 0 && i1 < vv.len() as i32 && j1 < vv[i].len() as i32 {
            let c = vv[i1 as usize][j1 as usize];
            if (dots_count && c == '.') || allowed_chars.contains(&c) {
                result.push((di, dj));
            }
        }
    }
    result
}

fn get_new_char(vv: &[Vec<char>], i: usize, j: usize) -> char {
    for dots_count in [true, false] {
        let dirs = candidates(vv, i, j, dots_count);
        if dirs.len() == 2 {
            return pipe_for(dirs[0], dirs[1]);
        }
    }
    '.'
}
