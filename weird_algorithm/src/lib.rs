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
