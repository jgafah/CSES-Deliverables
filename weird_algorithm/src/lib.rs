//! CSES 1068 - Weird Algorithm
//! https://cses.fi/problemset/task/1068
//!
//! Start from n. If n is even divide by 2, if odd do 3n + 1. Stop at 1.
//! Print every value on one line.
//!
//! The math is the same in every version, what changes is how the output
//! string is built (see README.md).

/// The sequence itself. Values go way above n: starting at 159487 the
/// sequence reaches 17 202 377 752, so this has to be u64.
pub fn sequence(mut n: u64) -> Vec<u64> {
    let mut out = vec![n];
    while n != 1 {
        if n.is_multiple_of(2) {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        out.push(n);
    }
    out
}

/// Approach 1: build the Vec, turn every number into its own String,
/// then join them with spaces.
/// One heap allocation per number + the Vec + the final String.
pub fn collect_join(n: u64) -> String {
    sequence(n)
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<String>>()
        .join(" ")
}

/// Approach 2: one String, append each number with write!.
/// No Vec and no String per number, but every number goes through
/// Rust's formatting machinery (fmt::Display).
pub fn write_fmt(mut n: u64) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    write!(s, "{n}").unwrap();
    while n != 1 {
        if n.is_multiple_of(2) {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        write!(s, " {n}").unwrap();
    }
    s
}

/// Approach 3: one byte buffer and write the digits ourselves.
/// Digits come out backwards (n % 10 is the last digit) so we fill a small
/// stack array from the end and copy it over.
pub fn manual_digits(mut n: u64) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    push_num(&mut buf, n);
    while n != 1 {
        if n.is_multiple_of(2) {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        buf.push(b' ');
        push_num(&mut buf, n);
    }
    // only ascii digits and spaces went in
    String::from_utf8(buf).unwrap()
}

fn push_num(buf: &mut Vec<u8>, mut x: u64) {
    let mut tmp = [0u8; 20]; // u64::MAX has 20 digits
    let mut i = tmp.len();
    loop {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
        if x == 0 {
            break;
        }
    }
    buf.extend_from_slice(&tmp[i..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(n: u64) -> [String; 3] {
        [collect_join(n), write_fmt(n), manual_digits(n)]
    }

    #[test]
    fn cses_example() {
        for s in all(3) {
            assert_eq!(s, "3 10 5 16 8 4 2 1");
        }
    }

    #[test]
    fn n_is_one() {
        for s in all(1) {
            assert_eq!(s, "1");
        }
    }

    #[test]
    fn powers_of_two() {
        for s in all(16) {
            assert_eq!(s, "16 8 4 2 1");
        }
    }

    #[test]
    fn goes_above_u32() {
        // 159487 is the smallest start <= 10^6 where the sequence passes u32::MAX
        let seq = sequence(159_487);
        let peak = *seq.iter().max().unwrap();
        assert_eq!(peak, 17_202_377_752);
        assert!(peak > u32::MAX as u64);
        assert_eq!(*seq.last().unwrap(), 1);
    }

    #[test]
    fn longest_under_a_million() {
        // 837799 has the longest sequence for n < 10^6: 524 steps -> 525 values
        assert_eq!(sequence(837_799).len(), 525);
    }

    #[test]
    fn all_versions_agree() {
        for n in (1..=1_000_000).step_by(997) {
            let [a, b, c] = all(n);
            assert_eq!(a, b, "n={n}");
            assert_eq!(a, c, "n={n}");
        }
    }

    #[test]
    fn max_input() {
        let [a, b, c] = all(1_000_000);
        assert!(a.starts_with("1000000 500000 250000 125000 "));
        assert!(a.ends_with(" 4 2 1"));
        assert_eq!(a, b);
        assert_eq!(a, c);
    }
}
