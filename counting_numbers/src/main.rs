use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_ascii_whitespace().map(|s| s.parse::<u64>().unwrap());
    let a = it.next().unwrap();
    let b = it.next().unwrap();
    println!("{}", counting_numbers::direct(a, b));
}
