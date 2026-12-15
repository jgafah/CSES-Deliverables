//! CSES 1743 - String Reorder
//! https://cses.fi/problemset/task/1743
//!
//! Reorder the letters (A-Z) so that no two neighbours are equal, and out of
//! all ways to do that print the alphabetically smallest one. -1 if impossible.
//!
//! Key fact: m letters can be arranged with no equal neighbours exactly when
//! no letter appears more than ceil(m / 2) = (m + 1) / 2 times
//! (the most common letter needs a gap after every copy).

/// Approach 1: greedy + feasibility check.
/// At every position try letters from A to Z (skipping the previous letter).
/// Take the first one where the letters that are LEFT afterwards can still
/// be arranged, i.e. their max count is <= (left + 1) / 2.
/// O(26 * 26 * n) worst case (26 candidates, each check scans 26 counts),
/// usually the first or second candidate works.
pub fn greedy_check(s: &[u8]) -> Option<Vec<u8>> {
    let n = s.len();
    let mut cnt = [0usize; 26];
    for &c in s {
        cnt[(c - b'A') as usize] += 1;
    }
    if *cnt.iter().max().unwrap() > n.div_ceil(2) {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    let mut prev = 26; // "no previous letter"
    for pos in 0..n {
        let left = n - pos - 1; // letters left after this position
        let mut chosen = None;
        for c in 0..26 {
            if cnt[c] == 0 || c == prev {
                continue;
            }
            cnt[c] -= 1;
            if *cnt.iter().max().unwrap() <= left.div_ceil(2) {
                chosen = Some(c);
                break;
            }
            cnt[c] += 1; // didn't work, put it back
        }
        let c = chosen?; // can't happen after the first check, but be safe
        out.push(b'A' + c as u8);
        prev = c;
    }
    Some(out)
}

/// Approach 2: greedy with a "forced letter" rule, no trial and error.
/// With m letters left: if m is odd and some letter has exactly (m + 1) / 2
/// copies, it has to go on every other position starting now, so it is
/// forced. Otherwise any letter works, so take the smallest one that is not
/// the previous letter.
/// O(26 * n): one scan of the counts per position, never undoes anything.
pub fn greedy_forced(s: &[u8]) -> Option<Vec<u8>> {
    let n = s.len();
    let mut cnt = [0usize; 26];
    for &c in s {
        cnt[(c - b'A') as usize] += 1;
    }
    if *cnt.iter().max().unwrap() > n.div_ceil(2) {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    let mut prev = 26;
    for pos in 0..n {
        let m = n - pos; // letters left, including this position
        let mut pick = 26;
        for (c, &k) in cnt.iter().enumerate() {
            if m % 2 == 1 && k == m.div_ceil(2) {
                pick = c; // forced
                break;
            }
            if pick == 26 && k > 0 && c != prev {
                pick = c; // smallest allowed, but keep looking for a forced one
            }
        }
        cnt[pick] -= 1;
        out.push(b'A' + pick as u8);
        prev = pick;
    }
    Some(out)
}

/// Approach 3 (only for small n, used to check the other two):
/// walk through all distinct orderings in alphabetical order with
/// next_permutation and return the first one without equal neighbours.
/// O(n! * n) worst case.
pub fn brute_force(s: &[u8]) -> Option<Vec<u8>> {
    let mut a = s.to_vec();
    a.sort_unstable();
    loop {
        if a.windows(2).all(|w| w[0] != w[1]) {
            return Some(a);
        }
        if !next_permutation(&mut a) {
            return None;
        }
    }
}

fn next_permutation(a: &mut [u8]) -> bool {
    let n = a.len();
    if n < 2 {
        return false;
    }
    let mut i = n - 1;
    while i > 0 && a[i - 1] >= a[i] {
        i -= 1;
    }
    if i == 0 {
        return false;
    }
    let mut j = n - 1;
    while a[j] <= a[i - 1] {
        j -= 1;
    }
    a.swap(i - 1, j);
    a[i..].reverse();
    true
}

/// random string of length n using the first `letters` letters
pub fn generate(n: usize, letters: u8, seed: u64) -> Vec<u8> {
    let mut s = seed | 1;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            b'A' + (s % letters as u64) as u8
        })
        .collect()
}
