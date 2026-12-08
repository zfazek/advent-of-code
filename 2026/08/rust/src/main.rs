const PART2_OFFSET: u64 = 100_000_000_000_000;

fn value(line: &str) -> &str {
    line.split_once(": ").expect("line must contain \": \"").1
}

/// Start position of round `n`, i.e. the length of the string before it.
fn round_start(seed_len: u64, n: u64) -> u64 {
    seed_len + n * (n + 1) / 2
}

/// Byte at 0-based position `p` of the infinite string, without building it.
///
/// Round `n` appends the reverse of `s[n..=2n]`, so position `j` within the
/// round maps back to `2n - j`, which is always a much smaller position.
fn byte_at(seed: &[u8], mut p: u64) -> u8 {
    let seed_len = seed.len() as u64;
    while p >= seed_len {
        // Largest n with round_start(n) <= p.
        let (mut lo, mut hi) = (0, 1_u64 << 32);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if round_start(seed_len, mid) <= p {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let n = lo;
        p = 2 * n - (p - round_start(seed_len, n));
    }
    seed[p as usize]
}

fn password(seed: &[u8], start: u64, len: u64) -> String {
    (start - 1..start - 1 + len)
        .map(|p| byte_at(seed, p) as char)
        .collect()
}

fn main() {
    let mut lines = include_str!("../../input.txt").lines();
    let seed = value(lines.next().unwrap()).as_bytes();
    let start: u64 = value(lines.next().unwrap()).parse().unwrap();
    let len: u64 = value(lines.next().unwrap()).parse().unwrap();

    println!("part1: {}", password(seed, start, len));
    println!("part2: {}", password(seed, start + PART2_OFFSET, len));
}
