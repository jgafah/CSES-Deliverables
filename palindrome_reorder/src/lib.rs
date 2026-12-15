//! CSES 1755 - Palindrome Reorder
//! https://cses.fi/problemset/task/1755
//!
//! Reorder the letters (A-Z) of a string into a palindrome, or say
//! "NO SOLUTION". A palindrome exists exactly when at most one letter
//! appears an odd number of times (that letter goes in the middle).

use std::collections::HashMap;

/// Approach 1: count the letters in a fixed array of 26 counters.
/// Left half = each letter count/2 times, then the one leftover copy of the
/// odd letter (if there is one), then the left half mirrored.
/// O(n) time, O(1) extra space for counting (26 counters) + the output.
pub fn count_array(s: &[u8]) -> Option<Vec<u8>> {
    let mut count = [0usize; 26];
    for &c in s {
        count[(c - b'A') as usize] += 1;
    }
    build(&count, s.len())
}

/// Approach 2: same idea, but count with a HashMap<u8, usize>.
/// Same O(n) on paper, but every letter goes through a hash function and a
/// table lookup instead of a direct array index.
pub fn hash_map(s: &[u8]) -> Option<Vec<u8>> {
    let mut map: HashMap<u8, usize> = HashMap::new();
    for &c in s {
        *map.entry(c).or_insert(0) += 1;
    }
    let mut count = [0usize; 26];
    for (c, k) in map {
        count[(c - b'A') as usize] = k;
    }
    build(&count, s.len())
}

/// shared by 1 and 2: turn letter counts into a palindrome
fn build(count: &[usize; 26], n: usize) -> Option<Vec<u8>> {
    let odd: Vec<usize> = (0..26).filter(|&i| count[i] % 2 == 1).collect();
    if odd.len() > 1 {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    for (i, &k) in count.iter().enumerate() {
        // k / 2 copies on the left. For the odd letter this is (k-1)/2,
        // the one copy left over goes in the middle.
        for _ in 0..k / 2 {
            out.push(b'A' + i as u8);
        }
    }
    let half = out.len();
    if let Some(&i) = odd.first() {
        out.push(b'A' + i as u8);
    }
    for j in (0..half).rev() {
        out.push(out[j]);
    }
    Some(out)
}

/// Approach 3: sort the letters, then equal letters are next to each other.
/// Walk through the sorted string two at a time: a matching pair gives one
/// letter for the left half, a lonely letter becomes the middle (only once).
/// O(n log n) time (the sort), O(n) extra space (sorted copy).
pub fn sort_pairs(s: &[u8]) -> Option<Vec<u8>> {
    let mut v = s.to_vec();
    v.sort_unstable();
    let mut left = Vec::with_capacity(s.len() / 2);
    let mut middle = None;
    let mut i = 0;
    while i < v.len() {
        if i + 1 < v.len() && v[i] == v[i + 1] {
            left.push(v[i]);
            i += 2;
        } else {
            if middle.is_some() {
                return None; // second letter with an odd count
            }
            middle = Some(v[i]);
            i += 1;
        }
    }
    let mut out = left.clone();
    out.extend(middle);
    out.extend(left.iter().rev());
    Some(out)
}

/// Test input: a random string of length n over the first `letters` letters
/// that CAN be made into a palindrome (made by mirroring, then shuffling).
pub fn generate(n: usize, letters: u8, seed: u64) -> Vec<u8> {
    let mut rng = Rng(seed | 1);
    let mut half: Vec<u8> = (0..n / 2).map(|_| b'A' + (rng.next() % letters as u64) as u8).collect();
    let mut v = half.clone();
    if n % 2 == 1 {
        v.push(b'A' + (rng.next() % letters as u64) as u8);
    }
    v.append(&mut half);
    for i in (1..v.len()).rev() {
        let j = (rng.next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

/// Test input: completely random string, almost never has a palindrome.
pub fn generate_random(n: usize, seed: u64) -> Vec<u8> {
    let mut rng = Rng(seed | 1);
    (0..n).map(|_| b'A' + (rng.next() % 26) as u8).collect()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// a valid answer is a palindrome that uses exactly the input letters
    fn valid(input: &[u8], out: &[u8]) -> bool {
        let mut a = input.to_vec();
        let mut b = out.to_vec();
        a.sort_unstable();
        b.sort_unstable();
        a == b && out.iter().eq(out.iter().rev())
    }

    fn all(s: &[u8]) -> [Option<Vec<u8>>; 3] {
        [count_array(s), hash_map(s), sort_pairs(s)]
    }

    fn check(s: &[u8], possible: bool) {
        for (i, r) in all(s).iter().enumerate() {
            match r {
                Some(out) => assert!(possible && valid(s, out), "algo {i}, input {:?}", String::from_utf8_lossy(s)),
                None => assert!(!possible, "algo {i} said no for {:?}", String::from_utf8_lossy(s)),
            }
        }
    }

    #[test]
    fn cses_example() {
        check(b"AAAACACBA", true);
    }

    #[test]
    fn small_cases() {
        check(b"A", true);
        check(b"AB", false);
        check(b"AAB", true);
        check(b"ABC", false);
        check(b"AAA", true); // odd letter appears 3 times, not just once
        check(b"AAABB", true);
        check(b"AAABBB", false);
        check(b"ZZZZZZZZZZZZZZZZZZZZZZZZZZZ", true);
    }

    #[test]
    fn brute_force_small() {
        // every string of length 1..=6 over A, B, C: compare with the rule
        // "at most one odd count"
        for len in 1..=6u32 {
            for code in 0..3u32.pow(len) {
                let mut x = code;
                let s: Vec<u8> = (0..len).map(|_| { let c = b'A' + (x % 3) as u8; x /= 3; c }).collect();
                let odd = (b'A'..=b'C').filter(|&c| s.iter().filter(|&&d| d == c).count() % 2 == 1).count();
                check(&s, odd <= 1);
            }
        }
    }

    #[test]
    fn max_size() {
        let n = 1_000_000;
        check(&generate(n, 26, 5), true);
        check(&generate(n - 1, 26, 6), true);
        check(&vec![b'Q'; n], true);
        check(&generate_random(n, 7), false); // random 26 letters is basically never possible
    }
}
