//! CSES 2220 - Counting Numbers
//! https://cses.fi/problemset/task/2220
//!
//! Count the integers in [a, b] that have no two equal neighbouring digits
//! (e.g. 121 counts, 112 doesn't). 0 <= a <= b <= 10^18.
//!
//! All the smart approaches compute f(N) = how many good numbers are in
//! [0, N], and then answer = f(b) - f(a - 1).

/// Approach 1: check every number in the range.
/// O((b - a) * digits) time. Fine for small ranges, hopeless for 10^18.
pub fn brute_force(a: u64, b: u64) -> u64 {
    (a..=b).filter(|&x| is_good(x)).count() as u64
}

fn is_good(mut x: u64) -> bool {
    let mut last = x % 10;
    x /= 10;
    while x > 0 {
        let d = x % 10;
        if d == last {
            return false;
        }
        last = d;
        x /= 10;
    }
    true
}

/// a - 1 doesn't exist for a = 0 (u64 can't go negative), and f(-1) would be 0
fn range(a: u64, b: u64, f: impl Fn(u64) -> u64) -> u64 {
    if a == 0 {
        f(b)
    } else {
        f(b) - f(a - 1)
    }
}

/// Approach 2: digit DP with memoization.
/// Go through the digits of N from the left. State:
///   pos     - which digit we are choosing
///   prev    - the digit we chose before (10 = none yet / still leading zeros)
///   tight   - are we still equal to N's prefix (then we can't go above N's digit)
/// Only states with tight == false are reused, so only those are memoized.
/// O(digits * 11 * 10) per bound, about 2 000 steps.
pub fn digit_dp(a: u64, b: u64) -> u64 {
    range(a, b, count_dp)
}

fn count_dp(n: u64) -> u64 {
    let digits: Vec<u8> = n.to_string().bytes().map(|c| c - b'0').collect();
    // memo[pos][prev], u64::MAX = not computed yet
    let mut memo = vec![[u64::MAX; 11]; digits.len()];
    go(0, 10, true, &digits, &mut memo)
}

fn go(pos: usize, prev: usize, tight: bool, digits: &[u8], memo: &mut [[u64; 11]]) -> u64 {
    if pos == digits.len() {
        return 1;
    }
    if !tight && memo[pos][prev] != u64::MAX {
        return memo[pos][prev];
    }
    let limit = if tight { digits[pos] as usize } else { 9 };
    let mut total = 0;
    for d in 0..=limit {
        if d == prev {
            continue;
        }
        // a 0 while we haven't started yet is a leading zero, not a real digit
        let next_prev = if prev == 10 && d == 0 { 10 } else { d };
        total += go(pos + 1, next_prev, tight && d == limit, digits, memo);
    }
    if !tight {
        memo[pos][prev] = total;
    }
    total
}

/// Approach 3: count directly, no recursion and no table.
/// For N with k digits:
///  - every good number with fewer digits: 1 (the number 0) + 9 + 9^2 + ... + 9^(k-1)
///    (first digit 1-9 = 9 choices, every next digit anything but the previous = 9)
///  - k-digit numbers below N: walk N's digits; at position i, every digit x
///    smaller than N's digit (and not equal to the previous one) can be
///    followed by anything good, that's 9^(k-1-i) numbers.
///    If N itself has two equal neighbours we stop there, nothing after it
///    can match N's prefix anymore.
///  - N itself, if it is good.
///
/// O(digits * 10) per bound, ~200 steps, no memory besides the digits.
pub fn direct(a: u64, b: u64) -> u64 {
    range(a, b, count_direct)
}

fn count_direct(n: u64) -> u64 {
    let digits: Vec<u64> = n.to_string().bytes().map(|c| (c - b'0') as u64).collect();
    let k = digits.len();
    let mut pow9 = [1u64; 20];
    for i in 1..20 {
        pow9[i] = pow9[i - 1] * 9;
    }

    // shorter numbers (including 0)
    let mut total = 1 + pow9[1..k].iter().sum::<u64>();
    if n < 10 {
        return n + 1; // 0..=n, all single digits are good
    }

    // k-digit numbers below n
    for i in 0..k {
        let lo = if i == 0 { 1 } else { 0 };
        for x in lo..digits[i] {
            if i > 0 && x == digits[i - 1] {
                continue;
            }
            total += pow9[k - 1 - i];
        }
        if i > 0 && digits[i] == digits[i - 1] {
            return total; // n's prefix already has equal neighbours
        }
    }
    total + 1 // n itself is good
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cses_example() {
        assert_eq!(brute_force(123, 321), 171);
        assert_eq!(digit_dp(123, 321), 171);
        assert_eq!(direct(123, 321), 171);
    }

    #[test]
    fn starting_at_zero() {
        for (a, b, want) in [(0, 0, 1), (0, 9, 10), (0, 10, 11), (0, 11, 11), (0, 100, 91)] {
            assert_eq!(brute_force(a, b), want, "{a} {b}");
            assert_eq!(digit_dp(a, b), want, "{a} {b}");
            assert_eq!(direct(a, b), want, "{a} {b}");
        }
    }

    #[test]
    fn prefix_from_zero_matches_brute_force() {
        // f(N) for every N up to 20 000, by keeping a running brute force count
        let mut running = 0;
        for n in 0..=20_000u64 {
            if is_good(n) {
                running += 1;
            }
            assert_eq!(digit_dp(0, n), running, "N={n}");
            assert_eq!(direct(0, n), running, "N={n}");
        }
    }

    #[test]
    fn random_ranges_match_brute_force() {
        let mut s = 777u64;
        for _ in 0..300 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let a = s % 3_000_000;
            let b = a + s % 5_000;
            assert_eq!(digit_dp(a, b), brute_force(a, b), "{a} {b}");
            assert_eq!(direct(a, b), brute_force(a, b), "{a} {b}");
        }
    }

    #[test]
    fn biggest_inputs() {
        // [0, 10^18]: 1 + 9 + 9^2 + ... + 9^18 (10^18 itself has two 0s next to each other)
        let want: u64 = (0..=18).map(|i| 9u64.pow(i)).sum();
        assert_eq!(digit_dp(0, 1_000_000_000_000_000_000), want);
        assert_eq!(direct(0, 1_000_000_000_000_000_000), want);
        // both methods agree on random huge ranges
        let mut s = 4242u64;
        for _ in 0..1_000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let b = s % 1_000_000_000_000_000_001;
            let a = (s >> 7) % (b + 1);
            assert_eq!(digit_dp(a, b), direct(a, b), "{a} {b}");
        }
    }
}
