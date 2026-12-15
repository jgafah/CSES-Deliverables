//! Tests for sum_of_two_values, run with `cargo test` in this folder

use sum_of_two_values::*;

fn ok(a: &[u32], x: u32, r: Option<(usize, usize)>) -> bool {
    match r {
        Some((i, j)) => i >= 1 && i < j && j <= a.len() && a[i - 1] + a[j - 1] == x,
        None => false,
    }
}

fn all(a: &[u32], x: u32) -> [Option<(usize, usize)>; 3] {
    [brute_force(a, x), two_pointers(a, x), hash_map(a, x)]
}

#[test]
fn cses_example() {
    let a = [2, 7, 5, 1];
    for r in all(&a, 8) {
        assert!(ok(&a, 8, r));
    }
}

#[test]
fn same_value_twice() {
    // x = 2 * a[i]: needs two DIFFERENT positions with that value
    for r in all(&[4], 8) {
        assert_eq!(r, None);
    }
    for r in all(&[4, 3, 1], 8) {
        assert_eq!(r, None);
    }
    let a = [4, 3, 4];
    for r in all(&a, 8) {
        assert_eq!(r, Some((1, 3)));
    }
}

#[test]
fn biggest_values() {
    // 10^9 + 10^9 = 2*10^9 > i32::MAX
    let a = [1_000_000_000, 5, 1_000_000_000];
    for r in all(&a, 2_000_000_000) {
        assert_eq!(r, Some((1, 3)));
    }
}

#[test]
fn value_bigger_than_x() {
    let a = [10, 1, 3];
    for r in all(&a, 4) {
        assert!(ok(&a, 4, r));
    }
}

#[test]
fn impossible() {
    let (a, x) = generate_impossible(2_000, 3);
    for r in all(&a, x) {
        assert_eq!(r, None);
    }
}

#[test]
fn random_against_brute_force() {
    let mut s = 12345u64;
    let mut rnd = |m: u64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % m };
    for _ in 0..3_000 {
        let n = 1 + rnd(12) as usize;
        let a: Vec<u32> = (0..n).map(|_| 1 + rnd(10) as u32).collect();
        let x = 1 + rnd(22) as u32;
        let expect = brute_force(&a, x).is_some();
        for r in all(&a, x) {
            assert_eq!(r.is_some(), expect, "{a:?} x={x}");
            if expect {
                assert!(ok(&a, x, r), "{a:?} x={x} -> {r:?}");
            }
        }
    }
}

#[test]
fn max_size() {
    let (mut a, _) = generate_impossible(200_000, 9);
    // plant one odd pair at the very end so the answer exists
    a[199_998] = 123;
    a[199_999] = 999_999_999 - 123;
    let x = 999_999_999;
    assert_eq!(two_pointers(&a, x), Some((199_999, 200_000)));
    assert_eq!(hash_map(&a, x), Some((199_999, 200_000)));
}
