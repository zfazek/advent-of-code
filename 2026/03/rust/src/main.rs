use std::collections::HashSet;

type Point = (i64, i64);

fn main() {
    let input = include_str!("../../input.txt");
    let points: HashSet<Point> = input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(j, _)| (i as i64, j as i64))
        })
        .collect();
    println!("{}", count_squares(&points, true));
    println!("{}", count_squares(&points, false));
}

fn count_squares(points: &HashSet<Point>, axis_aligned_only: bool) -> i32 {
    let mut count = 0;
    for &(i, j) in points {
        for &(qi, qj) in points {
            let di = qi - i;
            let dj = qj - j;
            if di < 0 || dj < 1 || (axis_aligned_only && di != 0) {
                continue;
            }
            if points.contains(&(i + dj, j - di)) && points.contains(&(qi + dj, qj - di)) {
                count += 1;
            }
        }
    }
    count
}
