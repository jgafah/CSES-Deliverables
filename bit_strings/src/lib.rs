//! CSES 1617 - Bit Strings
//! https://cses.fi/problemset/task/1617
//!
//! How many bit strings of length n are there? Every position is 0 or 1,
//! so the answer is 2^n, printed modulo 10^9 + 7.

pub const MOD: u64 = 1_000_000_007;

/// Approach 1: start at 1 and double n times, taking % MOD every step.
/// O(n) time, O(1) space.
pub fn linear_mod(n: u64) -> u64 {
    let mut x = 1;
    for _ in 0..n {
        x = x * 2 % MOD;
    }
    x
}

/// Approach 2: same loop, but instead of `%` we subtract MOD when we go over.
/// x < MOD so 2x < 2*MOD, which means one subtraction is always enough.
/// Still O(n), just a cheaper step than a division.
pub fn linear_sub(n: u64) -> u64 {
    let mut x = 1;
    for _ in 0..n {
        x *= 2;
        if x >= MOD {
            x -= MOD;
        }
    }
    x
}

/// Approach 3: fast exponentiation (square and multiply).
/// 2^13 = 2^8 * 2^4 * 2^1 (13 = 1101 in binary), so we square the base
/// once per bit of n and multiply it in when the bit is 1.
/// O(log n) time, O(1) space.
pub fn fast_pow(mut n: u64) -> u64 {
    let mut base: u64 = 2;
    let mut result: u64 = 1;
    while n > 0 {
        if n & 1 == 1 {
            // both factors are < MOD ~ 10^9, so the product is < 10^18,
            // fits in u64 (max ~1.8 * 10^19) but not in u32
            result = result * base % MOD;
        }
        base = base * base % MOD;
        n >>= 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(n: u64) -> [u64; 3] {
        [linear_mod(n), linear_sub(n), fast_pow(n)]
    }

    #[test]
    fn cses_example() {
        assert_eq!(all(3), [8; 3]);
    }

    #[test]
    fn small_values_are_plain_powers() {
        for n in 0..30 {
            assert_eq!(all(n), [1u64 << n; 3], "n={n}");
        }
    }

    #[test]
    fn first_wrap_around() {
        // 2^30 = 1073741824 > MOD, so the first value that actually gets reduced
        assert_eq!(all(30), [1_073_741_824 - MOD; 3]);
    }

    #[test]
    fn known_values() {
        // checked with Python: pow(2, n, 10**9 + 7)
        assert_eq!(all(100), [976_371_285; 3]);
        assert_eq!(all(1_000_000), [235_042_059; 3]);
    }

    #[test]
    fn all_agree() {
        for n in (0..20_000).step_by(37) {
            let [a, b, c] = all(n);
            assert_eq!(a, b, "n={n}");
            assert_eq!(a, c, "n={n}");
        }
    }
}
