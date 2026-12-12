#![allow(clippy::needless_range_loop)]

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

    // Part 1: only the forced fills.
    while fill_one(&mut vv) {}
    println!("{}", checksum(&vv));

    // Part 2: guess the remaining blanks so that everything is one loop.
    let vv = solve(vv).expect("no solution");
    println!("{}", checksum(&vv));
}

fn checksum(vv: &[Vec<char>]) -> u64 {
    let mut sum = 0;
    for (i, v) in vv.iter().enumerate() {
        for (j, &c) in v.iter().enumerate() {
            let weight = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => continue,
            };
            sum += (1 + i as u64 + j as u64 * 1000) * weight;
        }
    }
    sum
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

/// The two directions a pipe character connects.
fn dirs_of(c: char) -> Option<[Dir; 2]> {
    match c {
        '|' => Some([UP, DOWN]),
        '-' => Some([LEFT, RIGHT]),
        'J' => Some([UP, LEFT]),
        '7' => Some([DOWN, LEFT]),
        'L' => Some([UP, RIGHT]),
        'F' => Some([DOWN, RIGHT]),
        _ => None,
    }
}

fn neighbour(vv: &[Vec<char>], i: usize, j: usize, (di, dj): Dir) -> Option<(usize, usize)> {
    let i1 = i as i32 + di;
    let j1 = j as i32 + dj;
    if i1 >= 0 && j1 >= 0 && (i1 as usize) < vv.len() && (j1 as usize) < vv[i1 as usize].len() {
        Some((i1 as usize, j1 as usize))
    } else {
        None
    }
}

/// No pipe points at a wall, a `#` or a pipe that does not point back,
/// and every blank cell still has at least two possible connections.
fn consistent(vv: &[Vec<char>]) -> bool {
    for i in 0..vv.len() {
        for j in 0..vv[i].len() {
            let c = vv[i][j];
            if c == '.' {
                if candidates(vv, i, j, true).len() < 2 {
                    return false;
                }
            } else if let Some(ds) = dirs_of(c) {
                for d in ds {
                    let Some((a, b)) = neighbour(vv, i, j, d) else {
                        return false;
                    };
                    let n = vv[a][b];
                    let back = (-d.0, -d.1);
                    if n != '.' && !dirs_of(n).is_some_and(|nd| nd.contains(&back)) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// True if a closed loop exists that does not cover every non-`#` cell.
fn has_small_loop(vv: &[Vec<char>]) -> bool {
    let total = vv.iter().flatten().filter(|&&c| c != '#').count();
    let mut visited = vec![vec![false; vv[0].len()]; vv.len()];
    for si in 0..vv.len() {
        for sj in 0..vv[si].len() {
            if visited[si][sj] || dirs_of(vv[si][sj]).is_none() {
                continue;
            }
            let (mut i, mut j) = (si, sj);
            let mut d = dirs_of(vv[i][j]).unwrap()[0];
            let mut count = 0;
            loop {
                visited[i][j] = true;
                count += 1;
                let Some((a, b)) = neighbour(vv, i, j, d) else { break };
                let Some(nd) = dirs_of(vv[a][b]) else { break };
                let back = (-d.0, -d.1);
                d = if nd[0] == back { nd[1] } else { nd[0] };
                (i, j) = (a, b);
                if (i, j) == (si, sj) {
                    if count != total {
                        return true;
                    }
                    break;
                }
            }
        }
    }
    false
}

/// Naive solver: fill forced cells, then guess every pipe for the first blank
/// cell and recurse. Returns the grid if it forms a single loop.
fn solve(mut vv: Vec<Vec<char>>) -> Option<Vec<Vec<char>>> {
    while fill_one(&mut vv) {}
    if !consistent(&vv) || has_small_loop(&vv) {
        return None;
    }
    let Some((i, j)) = (0..vv.len())
        .flat_map(|i| (0..vv[i].len()).map(move |j| (i, j)))
        .find(|&(i, j)| vv[i][j] == '.')
    else {
        return Some(vv);
    };
    for c in ['|', '-', 'F', '7', 'L', 'J'] {
        let mut next = vv.clone();
        next[i][j] = c;
        if let Some(solution) = solve(next) {
            return Some(solution);
        }
    }
    None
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
