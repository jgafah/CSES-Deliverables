//! Tests for bit_strings, run with `cargo test` in this folder

use bit_strings::*;

fn all(n: u64) -> [u64; 3] {
    [linear_mod(n), linear_sub(n), fast_pow(n)]
}

#[test]
fn cses_example() {
    assert_eq!(all(3), [8; 3]);
}

#[test]
fn small_values_are_plain_powers() {
    for n in 0..30 {
        assert_eq!(all(n), [1u64 << n; 3], "n={n}");
    }
}

#[test]
fn first_wrap_around() {
    // 2^30 = 1073741824 > MOD, so the first value that actually gets reduced
    assert_eq!(all(30), [1_073_741_824 - MOD; 3]);
}

#[test]
fn known_values() {
    // checked with Python: pow(2, n, 10**9 + 7)
    assert_eq!(all(100), [976_371_285; 3]);
    assert_eq!(all(1_000_000), [235_042_059; 3]);
}

#[test]
fn all_agree() {
    for n in (0..20_000).step_by(37) {
        let [a, b, c] = all(n);
        assert_eq!(a, b, "n={n}");
        assert_eq!(a, c, "n={n}");
    }
}
