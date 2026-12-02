fn main() {
    let input1 = include_str!("../../input.txt");
    let input2 = include_str!("../../input.txt");
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    part1(input1, &pattern);
    part2(input2, &pattern);
}

fn index(c: char, pattern: &[char]) -> usize {
    pattern.iter().position(|&p| p == c).unwrap()
}

fn count(program: &[char], pattern: &[char]) -> usize {
    let n = pattern.len();
    let mut pointer = 0;
    let mut counter = 0;
    for &p in program {
        pointer %= n;
        let pp = pattern[pointer];
        let idx = index(p, pattern);
        let idx2 = index(pp, pattern);
        let diff = if p == pp {
            n
        } else if idx > idx2 {
            idx - idx2
        } else {
            n - idx2 + idx
        };
        counter += diff;
        pointer += diff;
    }
    counter
}

fn part1(input: &str, pattern: &[char]) {
    for program in input.lines() {
        let chars: Vec<char> = program.trim().chars().collect();
        let counter = count(&chars, pattern);
        println!("{counter}");
    }
}

fn part2(input: &str, pattern: &[char]) {
    let n = pattern.len();
    for program in input.lines() {
        let mut chars: Vec<char> = program.trim().chars().collect();
        chars.sort_by_key(|&c| (n - index(c, pattern)) % n);
        let counter = count(&chars, pattern);
        println!("{counter}");
    }
}
