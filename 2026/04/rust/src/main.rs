fn main() {
    let input = include_str!("../../input.txt");
    part1(input);
    part2(input);
}

/// Shortest word length L such that barcode[i] == word[i % L] for every known
/// (non-'?') char. For each L the word is derived from the known chars of each
/// residue class i % L, so no words are generated.
fn shortest_len(barcode: &[u8]) -> usize {
    for l in 1..=barcode.len() {
        let mut word = vec![b'?'; l];
        let mut ok = true;
        for (i, &b) in barcode.iter().enumerate() {
            if b == b'?' {
                continue;
            }
            let w = &mut word[i % l];
            if *w == b'?' {
                *w = b;
            } else if *w != b {
                ok = false;
                break;
            }
        }
        if ok {
            return l;
        }
    }
    1
}

/// Each line is its own barcode; sum of the shortest lengths.
fn part1(input: &str) {
    let count: usize = input.lines().map(|l| shortest_len(l.as_bytes())).sum();
    println!("part1: {count}");
}

/// All lines joined into one barcode.
fn part2(input: &str) {
    let barcode: Vec<u8> = input.lines().flat_map(|l| l.bytes()).collect();
    println!("part2: {}", shortest_len(&barcode));
}
