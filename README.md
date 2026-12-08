# CSES benchmarks

Solutions to CSES problems (https://cses.fi/problemset/) in Rust. Each problem has at least two
algorithms, a Criterion benchmark that runs every algorithm on every test case, and a README with
the interpretation of the results.

| problem | folder |
|---------|--------|
| Missing Number (1083) | [missing_number](missing_number/) |

```
cargo test                 # all tests
cargo bench -p <problem>   # benchmarks for one problem, html report ends up in target/criterion/
```
