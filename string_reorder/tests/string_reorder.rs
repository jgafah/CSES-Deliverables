//! Tests for string_reorder, run with `cargo test` in this folder

use string_reorder::*;

fn fast(s: &[u8]) -> [Option<Vec<u8>>; 2] {
    [greedy_check(s), greedy_forced(s)]
}

#[test]
fn cses_example() {
    for r in fast(b"HATTIVATTI") {
        assert_eq!(r.as_deref(), Some(&b"AHATITITVT"[..]));
    }
    assert_eq!(brute_force(b"HATTIVATTI").as_deref(), Some(&b"AHATITITVT"[..]));
}

#[test]
fn small_cases() {
    let cases: [(&[u8], Option<&[u8]>); 7] = [
        (b"A", Some(b"A")),
        (b"AA", None),
        (b"AAB", Some(b"ABA")),
        (b"ABB", Some(b"BAB")),
        (b"AAABB", Some(b"ABABA")),
        (b"AAAB", None),
        (b"CBA", Some(b"ABC")),
    ];
    for (s, want) in cases {
        for r in fast(s) {
            assert_eq!(r.as_deref(), want, "{}", String::from_utf8_lossy(s));
        }
    }
}

#[test]
fn every_small_string_against_brute_force() {
    // every string of length 1..=7 over A, B, C (3^7 = 2187 at the top)
    for len in 1..=7u32 {
        for code in 0..3u32.pow(len) {
            let mut x = code;
            let s: Vec<u8> = (0..len).map(|_| { let c = b'A' + (x % 3) as u8; x /= 3; c }).collect();
            let want = brute_force(&s);
            for r in fast(&s) {
                assert_eq!(r, want, "{}", String::from_utf8_lossy(&s));
            }
        }
    }
}

#[test]
fn random_against_brute_force() {
    for seed in 0..400 {
        let n = 1 + (seed % 9) as usize;
        let s = generate(n, 4, seed * 7 + 1);
        let want = brute_force(&s);
        for r in fast(&s) {
            assert_eq!(r, want, "{}", String::from_utf8_lossy(&s));
        }
    }
}

#[test]
fn max_size() {
    let n = 1_000_000;
    let s = generate(n, 26, 3);
    let [a, b] = fast(&s);
    let a = a.unwrap();
    assert_eq!(Some(a.clone()), b);
    assert!(a.windows(2).all(|w| w[0] != w[1]));
    let (mut x, mut y) = (a.clone(), s.clone());
    x.sort_unstable();
    y.sort_unstable();
    assert_eq!(x, y);

    // the most common letter exactly at the limit: still possible
    let mut tight = vec![b'Z'; n / 2];
    tight.extend(generate(n / 2, 25, 4));
    let [a, b] = fast(&tight);
    assert!(a.is_some());
    assert_eq!(a, b);

    // one more Z than allowed
    let mut too_many = vec![b'Z'; n / 2 + 1];
    too_many.extend(generate(n / 2 - 1, 25, 4));
    assert_eq!(fast(&too_many), [None, None]);
}
