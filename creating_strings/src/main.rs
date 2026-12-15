use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let list = creating_strings::count_backtrack(input.trim());

    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", list.len()).unwrap();
    for s in list {
        writeln!(out, "{s}").unwrap();
    }
}
