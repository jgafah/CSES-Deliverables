//! Tests for counting_numbers, run with `cargo test` in this folder

use counting_numbers::*;

#[test]
fn cses_example() {
    assert_eq!(brute_force(123, 321), 171);
    assert_eq!(digit_dp(123, 321), 171);
    assert_eq!(direct(123, 321), 171);
}

#[test]
fn starting_at_zero() {
    for (a, b, want) in [(0, 0, 1), (0, 9, 10), (0, 10, 11), (0, 11, 11), (0, 100, 91)] {
        assert_eq!(brute_force(a, b), want, "{a} {b}");
        assert_eq!(digit_dp(a, b), want, "{a} {b}");
        assert_eq!(direct(a, b), want, "{a} {b}");
    }
}

#[test]
fn prefix_from_zero_matches_brute_force() {
    // f(N) for every N up to 20 000, by keeping a running brute force count
    let mut running = 0;
    for n in 0..=20_000u64 {
        if is_good(n) {
            running += 1;
        }
        assert_eq!(digit_dp(0, n), running, "N={n}");
        assert_eq!(direct(0, n), running, "N={n}");
    }
}

#[test]
fn random_ranges_match_brute_force() {
    let mut s = 777u64;
    for _ in 0..300 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let a = s % 3_000_000;
        let b = a + s % 5_000;
        assert_eq!(digit_dp(a, b), brute_force(a, b), "{a} {b}");
        assert_eq!(direct(a, b), brute_force(a, b), "{a} {b}");
    }
}

#[test]
fn biggest_inputs() {
    // [0, 10^18]: 1 + 9 + 9^2 + ... + 9^18 (10^18 itself has two 0s next to each other)
    let want: u64 = (0..=18).map(|i| 9u64.pow(i)).sum();
    assert_eq!(digit_dp(0, 1_000_000_000_000_000_000), want);
    assert_eq!(direct(0, 1_000_000_000_000_000_000), want);
    // both methods agree on random huge ranges
    let mut s = 4242u64;
    for _ in 0..1_000 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let b = s % 1_000_000_000_000_000_001;
        let a = (s >> 7) % (b + 1);
        assert_eq!(digit_dp(a, b), direct(a, b), "{a} {b}");
    }
}
