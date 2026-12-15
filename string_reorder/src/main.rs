use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim().as_bytes();
    let mut out = io::stdout().lock();
    match string_reorder::greedy_forced(s) {
        Some(r) => {
            out.write_all(&r).unwrap();
            out.write_all(b"\n").unwrap();
        }
        None => writeln!(out, "-1").unwrap(),
    }
}
