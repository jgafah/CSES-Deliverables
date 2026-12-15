//! Tests for two_sets, run with `cargo test` in this folder

use two_sets::*;

/// checks that a and b together are exactly 1..=n and have equal sums
fn valid(n: u32, split: &Split) -> bool {
    let Some((a, b)) = split else { return false };
    let mut seen = vec![false; n as usize + 1];
    for &x in a.iter().chain(b.iter()) {
        if x == 0 || x > n || seen[x as usize] {
            return false;
        }
        seen[x as usize] = true;
    }
    let sa: u64 = a.iter().map(|&x| x as u64).sum();
    let sb: u64 = b.iter().map(|&x| x as u64).sum();
    a.len() + b.len() == n as usize && sa == sb && !a.is_empty() && !b.is_empty()
}

fn all(n: u32) -> [Split; 3] {
    [greedy_mark(n), greedy_direct(n), pattern(n)]
}

#[test]
fn cses_examples() {
    for s in all(7) {
        assert!(valid(7, &s));
    }
    for s in all(6) {
        assert!(s.is_none());
    }
}

#[test]
fn possible_exactly_when_n_mod_4_is_0_or_3() {
    for n in 1..=2000 {
        let possible = n % 4 == 0 || n % 4 == 3;
        for (i, s) in all(n).iter().enumerate() {
            if possible {
                assert!(valid(n, s), "algorithm {i} gave a bad split for n={n}");
            } else {
                assert!(s.is_none(), "algorithm {i} said yes for n={n}");
            }
        }
    }
}

#[test]
fn max_size() {
    // 10^6 % 4 == 0 and 999 999 % 4 == 3, both at the CSES limit
    for n in [1_000_000, 999_999] {
        for s in all(n) {
            assert!(valid(n, &s), "n={n}");
        }
    }
    assert!(all(999_998).iter().all(|s| s.is_none()));
}
