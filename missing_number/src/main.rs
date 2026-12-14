// Solution as submitted to CSES: reads stdin, prints the answer.
// Uses the sum formula (fastest in the benchmarks, see README.md).
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_ascii_whitespace().map(|s| s.parse::<u32>().unwrap());

    let n = it.next().unwrap();
    let nums: Vec<u32> = it.collect();

    println!("{}", missing_number::sum_formula(&nums, n));
}
