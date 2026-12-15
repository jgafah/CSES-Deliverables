# Weird Algorithm (CSES 1068)

Task: https://cses.fi/problemset/task/1068

Start from n (1 <= n <= 10^6). If n is even divide it by 2, if it's odd do 3n + 1. Stop at 1 and print
every value on one line. (This is the Collatz sequence.)

```
cargo test -p weird_algorithm
cargo run --release -p weird_algorithm      # type n, then Enter
cargo bench -p weird_algorithm --bench weird_algorithm
```

## The algorithms

The math is the same everywhere: n is at most 10^6 and the sequence is short (at most 525 values for any
n <= 10^6, the longest one starts at 837 799). So the only real work is **turning the numbers into the output
text**, and that's what the three versions do differently.

**1. `collect_join`**: build a `Vec<u64>` with the sequence, turn every number into its own `String` with
`to_string()`, put those in a `Vec<String>` and `join(" ")` them.

**2. `write_fmt`**: one `String`, and `write!(s, " {n}")` for every value. No Vec and no String per number,
but every number goes through Rust's formatting code (`fmt::Display`), which is general purpose (handles
padding, width, etc.) so it does more than we need.

**3. `manual_digits`**: one `Vec<u8>` with 4096 bytes reserved up front. Each number is converted by hand:
`x % 10` is the last digit, so the digits are written backwards into a 20-byte array on the stack and then
copied into the buffer.

Everything uses `u64`, see "Bugs I hit".

## Complexity

L = number of values in the sequence (≤ 525 for n ≤ 10^6), D = digits per value (≤ 11 here).

| algorithm       | time      | extra space | heap allocations |
|-----------------|-----------|-------------|------------------|
| `collect_join`  | O(L · D)  | O(L · D)    | about L + 3 (one String per number, the Vec<u64>, the Vec<String>, the result) plus regrowing the Vecs |
| `write_fmt`     | O(L · D)  | O(L · D)    | ~log(L·D) (the String doubles when it's full) |
| `manual_digits` | O(L · D)  | O(L · D)    | 1 (4096 bytes is enough: the longest output, n = 837 799, is 3 910 bytes) |

All three are the same O(), the output itself has to be produced. The difference is in the constant, mostly
in how much they talk to the memory allocator.

## Benchmark setup

Criterion, `benches/weird_algorithm.rs`, n passed through `black_box`. Every algorithm on every case:

- n = 3 (CSES example, 8 values)
- n = 27 (112 values, classic example that goes up to 9 232)
- n = 159 487 (184 values, the first n where the sequence goes above `u32::MAX`)
- n = 837 799 (525 values, the longest sequence for n ≤ 10^6)
- n = 1 000 000 (CSES max input, 153 values)

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| case | collect_join | write_fmt | manual_digits |
|---|---:|---:|---:|
| n=3 (8 values) | 240 ns | 163 ns | 86.5 ns |
| n=27 (112 values) | 5.09 µs | 2.09 µs | 891 ns |
| n=159487 (u64 peak) | 8.13 µs | 3.81 µs | 1.71 µs |
| n=837799 (525 values) | 23.4 µs | 11.3 µs | 6.24 µs |
| n=1000000 (153 values) | 6.99 µs | 2.99 µs | 1.27 µs |

Per value at n = 837 799: collect_join ~45 ns, write_fmt ~22 ns, manual_digits ~12 ns.

## Interpretation

**Ranking is the same on every case:** `manual_digits` < `write_fmt` < `collect_join`, roughly 1 : 2 : 4.
Even the slowest is ~23 µs, so all of them pass CSES easily; the difference only matters if you had to do
this a lot of times.

**Cache is not the issue here.** The biggest output is 3.9 KB, so everything easily fits in the 48 KiB L1
cache. The time goes into **instructions and heap allocations**, not into waiting for memory.

**Why `collect_join` is slowest (memory impact):** it does a heap allocation for every single number
(`to_string()` creates a new String), plus the two Vecs, plus the joined result. A malloc + free pair costs
tens of nanoseconds each because the allocator has to find a free block and keep its bookkeeping. On top
of that the data is spread out: the `Vec<String>` only stores pointers, and the actual digits of each number
are in separate little blocks somewhere on the heap. `join` has to follow every pointer to a different
place in memory (pointer chasing) to copy the text together. Everything ends up being copied twice
(number -> own String -> final String).

**`write_fmt` is ~2x faster** because there's only one String that grows by doubling, so only a handful of
allocations in total, and the digits are written directly into their final place. What's left is the cost
of the formatting machinery: `write!` goes through `fmt::Write` and `Display`, which is generic code with
dynamic dispatch and support for things like padding that we don't use.

**`manual_digits` is fastest** because it does exactly one allocation (4096 bytes is always enough) and
the digit loop is tiny: `% 10` and `/ 10` by a constant are turned into a multiply + shift by the compiler
(no slow division instruction). The buffer is written strictly left to right, the best case for the
cache, and the 20-byte temp array lives on the stack.

**n = 3 shows the fixed costs:** with only 8 values, collect_join still pays for 3 extra allocations
(~240 ns vs ~86 ns), so fixed allocation cost is visible even for tiny inputs.

**Conclusion:** `manual_digits` is used in `src/main.rs`. Lesson: when output is the main work, avoid one
allocation per item and write into one buffer.

## Bugs I hit along the way

1. **`u32` overflow that my tests didn't catch.** First version used `u32` for the values because n ≤ 10^6.
   But the sequence goes way above n: starting from 159 487 it reaches 17 202 377 752, about 4x `u32::MAX`
   (4 294 967 295). All my tests still passed, because only **109** of the million possible inputs ever go
   above `u32::MAX`, and my "all versions agree" test only tried every 997th n, which happens to miss every
   one of them. Running n = 159 487 by hand showed it: the debug build panics with "attempt to multiply with
   overflow", and the release build (what CSES runs) silently wraps around and prints 246 numbers instead of
   the correct 184, which would be WRONG ANSWER. Fixed by using `u64` for the values (the biggest value for
   any n ≤ 10^6 is about 5.7·10^10, far below `u64::MAX`). I added a test for n = 159 487 and a benchmark
   case for it. Lesson: the input limit (n ≤ 10^6) says nothing about how big the values get *during* the
   computation.
