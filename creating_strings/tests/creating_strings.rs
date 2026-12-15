//! Tests for creating_strings, run with `cargo test` in this folder

use creating_strings::*;

fn all(s: &str) -> [Vec<String>; 3] {
    [recursive_set(s), next_permutation(s), count_backtrack(s)]
}

#[test]
fn cses_example() {
    for v in all("aabac") {
        assert_eq!(v.len(), 20);
        assert_eq!(v.first().unwrap(), "aaabc");
        assert_eq!(v.last().unwrap(), "cbaaa");
    }
}

#[test]
fn tiny() {
    for v in all("a") {
        assert_eq!(v, ["a"]);
    }
    for v in all("ba") {
        assert_eq!(v, ["ab", "ba"]);
    }
    for v in all("aab") {
        assert_eq!(v, ["aab", "aba", "baa"]);
    }
}

#[test]
fn counts_match_multinomial() {
    // number of distinct strings = n! / (c1! * c2! * ...)
    let cases = [
        ("abcdefgh", 40_320),
        ("aabbccdd", 2_520),
        ("aaaabbbb", 70),
        ("aaaaaaaa", 1),
        ("hgfedcba", 40_320),
        ("zzzyyyxx", 560),
    ];
    for (s, k) in cases {
        for v in all(s) {
            assert_eq!(v.len(), k, "{s}");
        }
    }
}

#[test]
fn all_three_give_identical_lists() {
    for s in ["abcdefgh", "aabbccdd", "abacabad", "qwerty", "mississ", "zzzzzzza"] {
        let [a, b, c] = all(s);
        assert_eq!(a, b, "{s}");
        assert_eq!(a, c, "{s}");
        // sorted and no duplicates
        assert!(a.windows(2).all(|w| w[0] < w[1]), "{s}");
    }
}
