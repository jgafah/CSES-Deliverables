//! CSES 1092 - Two Sets
//! https://cses.fi/problemset/task/1092
//!
//! Split 1..=n into two sets with the same sum, or say it's impossible.
//!
//! Total = n(n+1)/2. It has to be even, and that happens exactly when
//! n % 4 == 0 or n % 4 == 3. When it's even, a split always exists
//! (both algorithms below construct one).

/// Returns Some((set1, set2)) or None if impossible.
pub type Split = Option<(Vec<u32>, Vec<u32>)>;

fn total(n: u32) -> u64 {
    let n = n as u64; // n = 10^6 gives 500 000 500 000, too big for u32
    n * (n + 1) / 2
}

/// Approach 1: greedy with a "taken" array.
/// Go from n down to 1 and put i in set 1 if it still fits in the target
/// (half the total). Then a second pass splits 1..=n using the array.
/// O(n) time, O(n) extra space (n bytes for the bool array) + 2 passes.
pub fn greedy_mark(n: u32) -> Split {
    let sum = total(n);
    if !sum.is_multiple_of(2) {
        return None;
    }
    let mut remaining = sum / 2;
    let mut taken = vec![false; n as usize + 1];
    for i in (1..=n).rev() {
        if i as u64 <= remaining {
            taken[i as usize] = true;
            remaining -= i as u64;
        }
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    for i in 1..=n {
        if taken[i as usize] {
            a.push(i);
        } else {
            b.push(i);
        }
    }
    Some((a, b))
}

/// Approach 2: same greedy, but push straight into the two sets in one pass.
/// The Vecs are allocated with the right capacity up front so they never
/// have to grow (and copy) while we push.
/// O(n) time, no extra space besides the output.
pub fn greedy_direct(n: u32) -> Split {
    let sum = total(n);
    if !sum.is_multiple_of(2) {
        return None;
    }
    let mut remaining = sum / 2;
    let mut a = Vec::with_capacity(n as usize);
    let mut b = Vec::with_capacity(n as usize);
    for i in (1..=n).rev() {
        if i as u64 <= remaining {
            a.push(i);
            remaining -= i as u64;
        } else {
            b.push(i);
        }
    }
    Some((a, b))
}

/// Approach 3: pattern, no searching at all.
/// Any 4 consecutive numbers k, k+1, k+2, k+3 split evenly:
///   k + (k+3) == (k+1) + (k+2)
/// n % 4 == 0: cut 1..=n into blocks of 4.
/// n % 4 == 3: {1, 2} vs {3} is balanced, then blocks of 4 starting at 4.
/// O(n) time, no branches that depend on the data.
pub fn pattern(n: u32) -> Split {
    let start = match n % 4 {
        0 => 1,
        3 => 3,
        _ => return None,
    };
    let mut a = Vec::with_capacity(n as usize / 2 + 2);
    let mut b = Vec::with_capacity(n as usize / 2 + 2);
    if n % 4 == 3 {
        a.extend([1, 2]);
        b.push(3);
    }
    let mut k = start;
    while k <= n {
        a.push(k);
        a.push(k + 3);
        b.push(k + 1);
        b.push(k + 2);
        k += 4;
    }
    Some((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// checks that a and b together are exactly 1..=n and have equal sums
    fn valid(n: u32, split: &Split) -> bool {
        let Some((a, b)) = split else { return false };
        let mut seen = vec![false; n as usize + 1];
        for &x in a.iter().chain(b.iter()) {
            if x == 0 || x > n || seen[x as usize] {
                return false;
            }
            seen[x as usize] = true;
        }
        let sa: u64 = a.iter().map(|&x| x as u64).sum();
        let sb: u64 = b.iter().map(|&x| x as u64).sum();
        a.len() + b.len() == n as usize && sa == sb && !a.is_empty() && !b.is_empty()
    }

    fn all(n: u32) -> [Split; 3] {
        [greedy_mark(n), greedy_direct(n), pattern(n)]
    }

    #[test]
    fn cses_examples() {
        for s in all(7) {
            assert!(valid(7, &s));
        }
        for s in all(6) {
            assert!(s.is_none());
        }
    }

    #[test]
    fn possible_exactly_when_n_mod_4_is_0_or_3() {
        for n in 1..=2000 {
            let possible = n % 4 == 0 || n % 4 == 3;
            for (i, s) in all(n).iter().enumerate() {
                if possible {
                    assert!(valid(n, s), "algorithm {i} gave a bad split for n={n}");
                } else {
                    assert!(s.is_none(), "algorithm {i} said yes for n={n}");
                }
            }
        }
    }

    #[test]
    fn max_size() {
        // 10^6 % 4 == 0 and 999 999 % 4 == 3, both at the CSES limit
        for n in [1_000_000, 999_999] {
            for s in all(n) {
                assert!(valid(n, &s), "n={n}");
            }
        }
        assert!(all(999_998).iter().all(|s| s.is_none()));
    }
}
