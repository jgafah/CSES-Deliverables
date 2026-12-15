//! Tests for weird_algorithm, run with `cargo test` in this folder

use weird_algorithm::*;

fn all(n: u64) -> [String; 3] {
    [collect_join(n), write_fmt(n), manual_digits(n)]
}

#[test]
fn cses_example() {
    for s in all(3) {
        assert_eq!(s, "3 10 5 16 8 4 2 1");
    }
}

#[test]
fn n_is_one() {
    for s in all(1) {
        assert_eq!(s, "1");
    }
}

#[test]
fn powers_of_two() {
    for s in all(16) {
        assert_eq!(s, "16 8 4 2 1");
    }
}

#[test]
fn goes_above_u32() {
    // 159487 is the smallest start <= 10^6 where the sequence passes u32::MAX
    let seq = sequence(159_487);
    let peak = *seq.iter().max().unwrap();
    assert_eq!(peak, 17_202_377_752);
    assert!(peak > u32::MAX as u64);
    assert_eq!(*seq.last().unwrap(), 1);
}

#[test]
fn longest_under_a_million() {
    // 837799 has the longest sequence for n < 10^6: 524 steps -> 525 values
    assert_eq!(sequence(837_799).len(), 525);
}

#[test]
fn all_versions_agree() {
    for n in (1..=1_000_000).step_by(997) {
        let [a, b, c] = all(n);
        assert_eq!(a, b, "n={n}");
        assert_eq!(a, c, "n={n}");
    }
}

#[test]
fn max_input() {
    let [a, b, c] = all(1_000_000);
    assert!(a.starts_with("1000000 500000 250000 125000 "));
    assert!(a.ends_with(" 4 2 1"));
    assert_eq!(a, b);
    assert_eq!(a, c);
}
