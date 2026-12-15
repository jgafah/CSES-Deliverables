use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_ascii_whitespace().map(|s| s.parse::<u32>().unwrap());
    let n = it.next().unwrap() as usize;
    let x = it.next().unwrap();
    let a: Vec<u32> = it.take(n).collect();

    match sum_of_two_values::two_pointers(&a, x) {
        Some((i, j)) => println!("{i} {j}"),
        None => println!("IMPOSSIBLE"),
    }
}
