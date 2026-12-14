//! CSES 1083 - Missing Number
//! https://cses.fi/problemset/task/1083
//!
//! We get n and a list of n-1 distinct numbers from 1..=n.
//! Exactly one number is missing, find it.
//!
//! Four ways of doing it, see README.md for the comparison.

/// Approach 1: Sort, then walk the sorted list and look for the first gap.
/// O(n log n) time, O(1) extra space (sorts in place, so the input gets changed!)
pub fn sort_scan(nums: &mut [u32], n: u32) -> u32 {
    nums.sort_unstable();
    for (i, &x) in nums.iter().enumerate() {
        // after sorting, position i should hold the value i + 1
        if x != i as u32 + 1 {
            return i as u32 + 1;
        }
    }
    // no gap found, so the missing one is the last number
    n
}

/// Approach 2: Mark every number we see in a bool array, then find the unmarked one.
/// O(n) time, O(n) extra space.
pub fn seen_array(nums: &[u32], n: u32) -> u32 {
    let mut seen = vec![false; n as usize + 1]; // index 0 is never used
    for &x in nums {
        seen[x as usize] = true;
    }
    for v in 1..=n {
        if !seen[v as usize] {
            return v;
        }
    }
    unreachable!("input always has exactly one missing number")
}

/// Approach 3: Gauss: 1 + 2 + ... + n = n(n+1)/2, subtract what we actually got.
/// O(n) time, O(1) extra space.
pub fn sum_formula(nums: &[u32], n: u32) -> u32 {
    let n = n as u64; // n(n+1)/2 is ~2*10^10 for n = 2*10^5, too big for u32
    let expected = n * (n + 1) / 2;
    let actual: u64 = nums.iter().map(|&x| x as u64).sum();
    (expected - actual) as u32
}

/// Approach 4: XOR everything from 1..=n with everything in the list.
/// Every number that appears twice cancels out (a ^ a = 0), the missing one is left.
///
/// O(n) time, O(1) extra space, and it can never overflow.
pub fn xor_trick(nums: &[u32], n: u32) -> u32 {
    let mut acc = 0;
    // 1..n + 1 instead of 1..=n: the inclusive range has an extra end check
    // that stops the compiler from using SIMD here (was ~6x slower, see README)
    for v in 1..n + 1 {
        acc ^= v;
    }
    for &x in nums {
        acc ^= x;
    }
    acc
}

/// Makes a test input: 1..=n without `missing`, shuffled with a fixed seed
/// so every run (and every benchmark) gets the same data.
pub fn generate(n: u32, missing: u32, seed: u64) -> Vec<u32> {
    let mut v: Vec<u32> = (1..=n).filter(|&x| x != missing).collect();
    // small xorshift rng so we don't need the rand crate
    let mut state = seed | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    // Fisher-Yates shuffle
    for i in (1..v.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
