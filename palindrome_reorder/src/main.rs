use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim().as_bytes();
    let mut out = io::stdout().lock();
    match palindrome_reorder::count_array(s) {
        Some(p) => {
            out.write_all(&p).unwrap();
            out.write_all(b"\n").unwrap();
        }
        None => writeln!(out, "NO SOLUTION").unwrap(),
    }
}
