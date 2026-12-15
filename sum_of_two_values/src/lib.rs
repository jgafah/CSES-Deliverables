//! CSES 1640 - Sum of Two Values
//! https://cses.fi/problemset/task/1640
//!
//! Find two different positions i, j with a[i] + a[j] == x.
//! n <= 2*10^5, values and x up to 10^9. Positions are 1-based.

use std::collections::HashMap;

/// Approach 1: try every pair.
/// O(n^2) time, O(1) extra space.
pub fn brute_force(a: &[u32], x: u32) -> Option<(usize, usize)> {
    for i in 0..a.len() {
        for j in i + 1..a.len() {
            // up to 2*10^9, fits in u32 (max ~4.29*10^9) but not i32
            if a[i] + a[j] == x {
                return Some((i + 1, j + 1));
            }
        }
    }
    None
}

/// Approach 2: sort (value, position) pairs, then two pointers.
/// Left starts at the smallest, right at the biggest. Sum too small -> move
/// left up, too big -> move right down.
/// O(n log n) time (the sort), O(n) extra space for the pairs.
pub fn two_pointers(a: &[u32], x: u32) -> Option<(usize, usize)> {
    let mut v: Vec<(u32, usize)> = a.iter().enumerate().map(|(i, &val)| (val, i + 1)).collect();
    v.sort_unstable();
    let (mut l, mut r) = (0, v.len().saturating_sub(1));
    while l < r {
        let s = v[l].0 + v[r].0;
        if s == x {
            let (p, q) = (v[l].1, v[r].1);
            return Some((p.min(q), p.max(q)));
        } else if s < x {
            l += 1;
        } else {
            r -= 1;
        }
    }
    None
}

/// Approach 3: one pass with a HashMap from value to position.
/// For each a[i], check if x - a[i] was already seen at an earlier position.
/// Look it up BEFORE inserting a[i], otherwise a[i] can pair with itself.
/// O(n) expected time, O(n) extra space for the map.
pub fn hash_map(a: &[u32], x: u32) -> Option<(usize, usize)> {
    let mut seen: HashMap<u32, usize> = HashMap::with_capacity(a.len());
    for (i, &v) in a.iter().enumerate() {
        if v < x {
            if let Some(&j) = seen.get(&(x - v)) {
                return Some((j, i + 1));
            }
        }
        seen.insert(v, i + 1);
    }
    None
}

/// Benchmark / test input where NO pair works: every value is even and x is
/// odd. That forces every algorithm to do all of its work.
pub fn generate_impossible(n: usize, seed: u64) -> (Vec<u32>, u32) {
    let mut s = seed | 1;
    let a = (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            ((s % 500_000_000) as u32 + 1) * 2 // even, 2..=10^9
        })
        .collect();
    (a, 999_999_999)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
