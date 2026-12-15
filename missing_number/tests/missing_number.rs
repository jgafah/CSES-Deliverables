//! Tests for missing_number, run with `cargo test` in this folder

use missing_number::*;

fn all(nums: &[u32], n: u32) -> [u32; 4] {
    let mut copy = nums.to_vec();
    [
        sort_scan(&mut copy, n),
        seen_array(nums, n),
        sum_formula(nums, n),
        xor_trick(nums, n),
    ]
}

#[test]
fn cses_example() {
    assert_eq!(all(&[2, 3, 1, 5], 5), [4; 4]);
}

#[test]
fn smallest_n() {
    assert_eq!(all(&[2], 2), [1; 4]);
    assert_eq!(all(&[1], 2), [2; 4]);
}

#[test]
fn missing_first_and_last() {
    assert_eq!(all(&generate(1000, 1, 7), 1000), [1; 4]);
    assert_eq!(all(&generate(1000, 1000, 7), 1000), [1000; 4]);
}

#[test]
fn max_size() {
    // n = 2*10^5 is the CSES limit
    let n = 200_000;
    for missing in [1, 12_345, 199_999, 200_000] {
        assert_eq!(all(&generate(n, missing, 42), n), [missing; 4]);
    }
}

#[test]
fn every_position_small_n() {
    // brute force: try every possible missing number for small n
    for n in 2..=60 {
        for missing in 1..=n {
            let input = generate(n, missing, n as u64 * 31 + missing as u64);
            assert_eq!(all(&input, n), [missing; 4], "n={n} missing={missing}");
        }
    }
}
