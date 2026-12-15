use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let n: u32 = input.trim().parse().unwrap();

    // up to 10^6 numbers to print, so build everything in one buffer
    // and write it out once instead of a println! per number
    let mut out = String::new();
    match two_sets::pattern(n) {
        None => out.push_str("NO\n"),
        Some((a, b)) => {
            out.push_str("YES\n");
            for set in [a, b] {
                out.push_str(&format!("{}\n", set.len()));
                let line: Vec<String> = set.iter().map(|x| x.to_string()).collect();
                out.push_str(&line.join(" "));
                out.push('\n');
            }
        }
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
