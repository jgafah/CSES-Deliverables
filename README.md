# CSES benchmarks

Solutions to CSES problems (https://cses.fi/problemset/) in Rust. Each problem has at least two
algorithms, a Criterion benchmark that runs every algorithm on every test case, and a README with
the interpretation of the results (approach, time/space complexity, and why one is faster in terms of
memory and caching).

| problem | CSES | folder | fastest approach |
|---------|------|--------|------------------|
| Missing Number | [1083](https://cses.fi/problemset/task/1083) | [missing_number](missing_number/) | sum formula (u64) |
| Weird Algorithm | [1068](https://cses.fi/problemset/task/1068) | [weird_algorithm](weird_algorithm/) | writing digits into one buffer |
| Bit Strings | [1617](https://cses.fi/problemset/task/1617) | [bit_strings](bit_strings/) | fast exponentiation |
| Two Sets | [1092](https://cses.fi/problemset/task/1092) | [two_sets](two_sets/) | n % 4 pattern |
| Palindrome Reorder | [1755](https://cses.fi/problemset/task/1755) | [palindrome_reorder](palindrome_reorder/) | counting array |
| Creating Strings | [1622](https://cses.fi/problemset/task/1622) | [creating_strings](creating_strings/) | next permutation |
| Tower of Hanoi | [2165](https://cses.fi/problemset/task/2165) | [tower_of_hanoi](tower_of_hanoi/) | bit trick |
| Sum of Two Values | [1640](https://cses.fi/problemset/task/1640) | [sum_of_two_values](sum_of_two_values/) | hash map |
| String Reorder | [1743](https://cses.fi/problemset/task/1743) | [string_reorder](string_reorder/) | greedy with forced letter |
| Counting Numbers | [2220](https://cses.fi/problemset/task/2220) | [counting_numbers](counting_numbers/) | direct counting |

```
cargo test                                  # all tests
cargo bench -p <problem> --bench <problem>  # benchmarks for one problem
cargo run --release -p <problem>            # the CSES solution, reads from stdin
```

Criterion's html report ends up in `target/criterion/report/index.html`.
