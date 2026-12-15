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
