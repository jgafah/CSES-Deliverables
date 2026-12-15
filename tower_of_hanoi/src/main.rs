use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let n: u32 = input.trim().parse().unwrap();
    let moves = tower_of_hanoi::recursive(n);

    // 65535 lines for n = 16, so buffer the output
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", moves.len()).unwrap();
    for (a, b) in moves {
        writeln!(out, "{a} {b}").unwrap();
    }
}
