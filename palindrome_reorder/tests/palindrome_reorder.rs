//! Tests for palindrome_reorder, run with `cargo test` in this folder

use palindrome_reorder::*;

/// a valid answer is a palindrome that uses exactly the input letters
fn valid(input: &[u8], out: &[u8]) -> bool {
    let mut a = input.to_vec();
    let mut b = out.to_vec();
    a.sort_unstable();
    b.sort_unstable();
    a == b && out.iter().eq(out.iter().rev())
}

fn all(s: &[u8]) -> [Option<Vec<u8>>; 3] {
    [count_array(s), hash_map(s), sort_pairs(s)]
}

fn check(s: &[u8], possible: bool) {
    for (i, r) in all(s).iter().enumerate() {
        match r {
            Some(out) => assert!(possible && valid(s, out), "algo {i}, input {:?}", String::from_utf8_lossy(s)),
            None => assert!(!possible, "algo {i} said no for {:?}", String::from_utf8_lossy(s)),
        }
    }
}

#[test]
fn cses_example() {
    check(b"AAAACACBA", true);
}

#[test]
fn small_cases() {
    check(b"A", true);
    check(b"AB", false);
    check(b"AAB", true);
    check(b"ABC", false);
    check(b"AAA", true); // odd letter appears 3 times, not just once
    check(b"AAABB", true);
    check(b"AAABBB", false);
    check(b"ZZZZZZZZZZZZZZZZZZZZZZZZZZZ", true);
}

#[test]
fn brute_force_small() {
    // every string of length 1..=6 over A, B, C: compare with the rule
    // "at most one odd count"
    for len in 1..=6u32 {
        for code in 0..3u32.pow(len) {
            let mut x = code;
            let s: Vec<u8> = (0..len).map(|_| { let c = b'A' + (x % 3) as u8; x /= 3; c }).collect();
            let odd = (b'A'..=b'C').filter(|&c| s.iter().filter(|&&d| d == c).count() % 2 == 1).count();
            check(&s, odd <= 1);
        }
    }
}

#[test]
fn max_size() {
    let n = 1_000_000;
    check(&generate(n, 26, 5), true);
    check(&generate(n - 1, 26, 6), true);
    check(&vec![b'Q'; n], true);
    check(&generate_random(n, 7), false); // random 26 letters is basically never possible
}
