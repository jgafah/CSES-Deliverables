//! Tests for tower_of_hanoi, run with `cargo test` in this folder

use tower_of_hanoi::*;

#[test]
fn cses_example() {
    let want = vec![(1, 2), (1, 3), (2, 3)];
    assert_eq!(recursive(2), want);
    assert_eq!(bit_trick(2), want);
    assert_eq!(simulate(2), want);
}

#[test]
fn one_disk() {
    for m in [recursive(1), bit_trick(1), simulate(1)] {
        assert_eq!(m, vec![(1, 3)]);
    }
}

#[test]
fn every_n_is_legal() {
    // up to the CSES max of 16, plus a few above it
    for n in 1..=20 {
        for (name, m) in [("recursive", recursive(n)), ("bit_trick", bit_trick(n)), ("simulate", simulate(n))] {
            if let Err(e) = check(n, &m) {
                panic!("{name}, n={n}: {e}");
            }
        }
    }
}

#[test]
fn all_produce_the_same_moves() {
    // the minimal solution is unique, so all three must agree exactly
    for n in 1..=16 {
        let r = recursive(n);
        assert_eq!(r, bit_trick(n), "n={n}");
        assert_eq!(r, simulate(n), "n={n}");
    }
}
