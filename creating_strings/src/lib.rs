//! CSES 1622 - Creating Strings
//! https://cses.fi/problemset/task/1622
//!
//! List every distinct string you can make by reordering the letters of
//! the input (n <= 8), in alphabetical order.
//! Letters can repeat, so "aab" only has 3 answers (aab, aba, baa), not 3! = 6.

use std::collections::BTreeSet;

/// Approach 1: generate all n! orderings with recursion (swapping letters
/// into place), and throw them into a BTreeSet. The set removes the
/// duplicates and keeps them sorted.
/// O(n! * n log(n!)) time, every one of the n! strings is its own heap allocation.
pub fn recursive_set(s: &str) -> Vec<String> {
    let mut chars: Vec<u8> = s.bytes().collect();
    let mut set = BTreeSet::new();
    permute(&mut chars, 0, &mut set);
    set.into_iter().collect()
}

fn permute(chars: &mut Vec<u8>, k: usize, set: &mut BTreeSet<String>) {
    if k == chars.len() {
        set.insert(String::from_utf8(chars.clone()).unwrap());
        return;
    }
    for i in k..chars.len() {
        chars.swap(k, i);
        permute(chars, k + 1, set);
        chars.swap(k, i);
    }
}

/// Approach 2: next permutation (same algorithm as C++ std::next_permutation).
/// Start from the sorted letters (smallest string), then repeatedly step to the
/// next bigger arrangement. Equal letters are handled by the comparisons, so
/// every distinct string comes out exactly once and already in order.
/// O(k * n) time for k distinct strings, works in place on one small array.
pub fn next_permutation(s: &str) -> Vec<String> {
    let mut a: Vec<u8> = s.bytes().collect();
    a.sort_unstable();
    let mut out = Vec::new();
    loop {
        out.push(String::from_utf8(a.clone()).unwrap());
        if !step(&mut a) {
            return out;
        }
    }
}

/// a -> next bigger arrangement. Returns false if a was already the biggest.
fn step(a: &mut [u8]) -> bool {
    let n = a.len();
    if n < 2 {
        return false;
    }
    // 1. rightmost i with a[i] < a[i+1]  (everything after i is decreasing)
    let mut i = n - 1;
    while i > 0 && a[i - 1] >= a[i] {
        i -= 1;
    }
    if i == 0 {
        return false;
    }
    let i = i - 1;
    // 2. rightmost j with a[j] > a[i], swap them
    let mut j = n - 1;
    while a[j] <= a[i] {
        j -= 1;
    }
    a.swap(i, j);
    // 3. the tail is still decreasing, reverse it to make it the smallest
    a[i + 1..].reverse();
    true
}

/// Approach 3: backtracking on letter counts.
/// Count each letter, then build the string position by position, trying
/// letters from 'a' to 'z' that still have copies left. Because we never
/// pick the same letter twice at the same position, there are no duplicates,
/// and trying letters in order means the output is already sorted.
/// O(k * n) time, no dedup needed.
pub fn count_backtrack(s: &str) -> Vec<String> {
    let mut count = [0u8; 26];
    for b in s.bytes() {
        count[(b - b'a') as usize] += 1;
    }
    let mut cur = Vec::with_capacity(s.len());
    let mut out = Vec::new();
    backtrack(&mut count, s.len(), &mut cur, &mut out);
    out
}

fn backtrack(count: &mut [u8; 26], n: usize, cur: &mut Vec<u8>, out: &mut Vec<String>) {
    if cur.len() == n {
        out.push(String::from_utf8(cur.clone()).unwrap());
        return;
    }
    for c in 0..26 {
        if count[c] > 0 {
            count[c] -= 1;
            cur.push(b'a' + c as u8);
            backtrack(count, n, cur, out);
            cur.pop();
            count[c] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
