use std::collections::BTreeMap;

fn main() {
    let input = include_str!("../../input.txt");
    let dirs = [
        ((-1, 0), ['F', '7', '|']),
        ((1, 0), ['L', 'J', '|']),
        ((0, -1), ['F', 'L', '-']),
        ((0, 1), ['7', 'J', '-']),
    ];
    let mut vv: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    'loop1: loop {
        // print(&vv);
        for i in 0..vv.len() {
            for j in 0..vv[i].len() {
                if vv[i][j] == '.' {
                    let c = get_new_char(&vv, &dirs, i, j);
                    if c != '.' {
                        vv[i][j] = c;
                        continue 'loop1;
                    }
                }
            }
        }
        for (i, _) in vv.iter().enumerate() {
            for j in 1..vv[i].len() - 1 {
                let c = vv[i][j];
                if c == '.' {
                    let b3 = vv[i][j - 1];
                    let b4 = vv[i][j + 1];
                    if ['F', 'L', '-'].contains(&b3) && ['7', 'J', '-'].contains(&b4) {
                        vv[i][j] = '-';
                        continue 'loop1;
                    }
                }
            }
        }
        for i in 1..vv.len() - 1 {
            for j in 0..vv[i].len() {
                let c = vv[i][j];
                if c == '.' {
                    let b1 = vv[i - 1][j];
                    let b2 = vv[i + 1][j];
                    if ['F', '7', '|'].contains(&b1) && ['L', 'J', '|'].contains(&b2) {
                        vv[i][j] = '|';
                        continue 'loop1;
                    }
                }
            }
        }
        break;
    }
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

fn _print(vv: &[Vec<char>]) {
    for i in vv {
        for j in i {
            print!("{j}");
        }
        println!();
    }
    println!();
}

fn get_new_char(vv: &[Vec<char>], dirs: &[((i32, i32), [char; 3])], i: usize, j: usize) -> char {
    let mut actual_dirs = Vec::new();
    let mut count = 0;
    for &((di, dj), allowed_chars) in dirs.iter() {
        let i1 = i as i32 + di;
        let j1 = j as i32 + dj;
        if i1 >= 0 && j1 >= 0 && i1 < vv.len() as i32 && j1 < vv[i].len() as i32 {
            let c = vv[i1 as usize][j1 as usize];
            if c == '.' || allowed_chars.contains(&c) {
                count += 1;
                actual_dirs.push((di, dj));
            }
        }
    }
    if count < 2 {
        return '.';
    }
    if count == 2 {
        let d1 = actual_dirs[0];
        let d2 = actual_dirs[1];
        if d1 == dirs[0].0 && d2 == dirs[1].0 {
            return '|';
        }
        if d1 == dirs[2].0 && d2 == dirs[3].0 {
            return '-';
        }
        if d1 == dirs[0].0 && d2 == dirs[2].0 {
            return 'J';
        }
        if d1 == dirs[1].0 && d2 == dirs[2].0 {
            return '7';
        }
        if d1 == dirs[0].0 && d2 == dirs[3].0 {
            return 'L';
        }
        if d1 == dirs[1].0 && d2 == dirs[3].0 {
            return 'F';
        }
    }
    let mut actual_dirs = Vec::new();
    let mut count = 0;
    for &((di, dj), allowed_chars) in dirs.iter() {
        let i1 = i as i32 + di;
        let j1 = j as i32 + dj;
        if i1 >= 0 && j1 >= 0 && i1 < vv.len() as i32 && j1 < vv[i].len() as i32 {
            let c = vv[i1 as usize][j1 as usize];
            if allowed_chars.contains(&c) {
                count += 1;
                actual_dirs.push((di, dj));
            }
        }
    }
    if count != 2 {
        return '.';
    }
    let d1 = actual_dirs[0];
    let d2 = actual_dirs[1];
    if d1 == dirs[0].0 && d2 == dirs[1].0 {
        return '|';
    }
    if d1 == dirs[2].0 && d2 == dirs[3].0 {
        return '-';
    }
    if d1 == dirs[0].0 && d2 == dirs[2].0 {
        return 'J';
    }
    if d1 == dirs[1].0 && d2 == dirs[2].0 {
        return '7';
    }
    if d1 == dirs[0].0 && d2 == dirs[3].0 {
        return 'L';
    }
    if d1 == dirs[1].0 && d2 == dirs[3].0 {
        return 'F';
    }
    '.'
}
