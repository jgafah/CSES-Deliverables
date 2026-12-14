# Missing Number (CSES 1083)

Task: https://cses.fi/problemset/task/1083

We get `n` and `n-1` distinct numbers from `1..=n`, one number is missing and we have to print it.
Limits: `2 <= n <= 2*10^5`, 1 second.

Run it:

```
cargo test -p missing_number
cargo run --release -p missing_number < input.txt
cargo bench -p missing_number --bench missing_number
```

## The four algorithms

All of them are in `src/lib.rs`.

**1. `sort_scan`**: sort the numbers, then walk through them. After sorting, position `i` should
contain `i + 1`. The first position where that is not true is the missing number. If there is no
such position, then `n` is missing.

**2. `seen_array`**: make a `Vec<bool>` of size `n + 1`, set `seen[x] = true` for every input number,
then look for the index that is still `false`.

**3. `sum_formula`**: `1 + 2 + ... + n = n(n+1)/2`. Add up the input and subtract it from that,
and what's left is the missing number. The sum has to be done in `u64`, because for `n = 2*10^5`
the total is about `2*10^10` and `u32` only goes to about `4.29*10^9` (see "Bugs I hit" below).

**4. `xor_trick`**: XOR all numbers `1..=n` and all input numbers together. `a ^ a = 0` and
`a ^ 0 = a`, so every number that shows up in both cancels out and only the missing one is left.
Same idea as the sum but it can't overflow.

## Complexity

| algorithm     | time         | extra space | notes                                   |
|---------------|--------------|-------------|-----------------------------------------|
| `sort_scan`   | O(n log n)   | O(1)*       | *sorts in place, so it changes the input. `sort_unstable` is pdqsort which uses O(log n) stack |
| `seen_array`  | O(n)         | O(n)        | `n + 1` bytes (a Rust `bool` is 1 byte) |
| `sum_formula` | O(n)         | O(1)        | one `u64` accumulator                   |
| `xor_trick`   | O(n)         | O(1)        | one `u32` accumulator                   |

## Benchmark setup

Criterion, `benches/missing_number.rs`. Every algorithm runs on every test case:

- shuffled input with `n` = 1 000, 10 000, 200 000 (the CSES max) and 2 000 000
- already sorted input with `n` = 200 000

2 000 000 is bigger than CSES allows, but I added it to see what happens when the data doesn't fit
in cache anymore. Inputs are generated with a fixed seed so every run uses the same data. `n` and the
input are passed through `black_box` so the compiler can't precompute anything. `sort_scan` uses
`iter_batched` so every iteration gets a fresh unsorted copy and the copy isn't timed.

Machine: Intel Xeon @ 2.30GHz (cloud VM, 2 cores), L1d 48 KiB/core, L2 2 MiB/core, L3 shared.
Rust 1.97, `cargo bench` (release profile).

## Results

Median times from Criterion:

| case              | sort_scan | seen_array | sum_formula | xor_trick |
|-------------------|----------:|-----------:|------------:|----------:|
| shuffled/1000     | 6.07 µs   | 667 ns     | 103 ns      | 106 ns    |
| shuffled/10000    | 81.4 µs   | 6.47 µs    | 934 ns      | 1.03 µs   |
| shuffled/200000   | 2.51 ms   | 262 µs     | 19.1 µs     | 21.5 µs   |
| shuffled/2000000  | 32.6 ms   | 4.09 ms    | 307 µs      | 415 µs    |
| sorted/200000     | 78.4 µs   | 130 µs     | 18.8 µs     | 21.5 µs   |

Time per element at the CSES size (n = 200 000, shuffled): sort ~12.6 ns, seen ~1.3 ns, sum ~0.095 ns, xor ~0.11 ns.

## Interpretation

**Ranking:** `sum_formula` ≈ `xor_trick` < `seen_array` < `sort_scan` on every shuffled case. At the CSES
limit sum is about 130x faster than sorting and 14x faster than the seen array. Every version passes
CSES easily (even sorting takes 2.5 ms of the 1 s limit), so the differences only show up in the benchmark.

**Why sum and xor are fastest (memory + cache):** they read the input once from start to end and keep
only one number in a register. Reading memory in order is the best case for the CPU: each 64-byte cache
line holds 16 `u32`s, and the hardware prefetcher sees the pattern and loads the next lines before
we need them. The loop body is also just one add or xor, so the compiler turns it into SIMD
instructions that handle many numbers per instruction. That's how we get below 0.1 ns per number.
At 2 000 000 the input is 8 MB, which is more than the 2 MiB L2, so it gets streamed from L3/RAM. The
time per element goes up (0.095 -> 0.15 ns), so we're limited by memory bandwidth there, not by the CPU.
xor is a bit slower than sum because it loops over the input and also over `1..n` (2 passes), while sum
gets the expected value from the formula in O(1).

**Why seen_array is ~10x slower than sum:** same O(n) but it touches memory differently. It writes
`seen[x]` where `x` is in random order, so every write goes to an unpredictable place in the array and the
prefetcher can't help. At n = 200 000 the array is 200 KB. That fits in L2 but not in L1 (48 KiB), so
most writes are L1 misses. You can see this clearly in the sorted vs shuffled case: same `n`, same
amount of work, but sorted input (writes go in order) takes **130 µs** and shuffled takes **262 µs**.
The only difference is the access pattern. At 2 000 000 the bool array is 2 MB plus 8 MB input, so it doesn't
fit in L2 anymore and the per element cost goes up from 1.3 ns to ~2 ns. It also has to allocate and zero
`n` bytes first, which the other two don't do, and it needs a second pass to find the `false`.

**Why sort_scan is slowest:** O(n log n) compares instead of O(n), and quicksort-style partitioning
has branches that depend on the data. With shuffled data those branches are basically random, so the
branch predictor misses a lot and each miss costs ~15-20 cycles. Partitioning itself is cache friendly
(it scans from both ends), but the data is read and moved log n times instead of once. It's also the only
version that writes to the input.

**Special case, sorted input:** `sort_scan` drops from 2.51 ms to **78 µs** (32x faster). Rust's
`sort_unstable` (pdqsort) checks for already sorted runs and finishes in a single O(n) pass. On sorted input it's
even faster than `seen_array`, because it doesn't allocate and only reads the data in order. Still slower
than sum though, because it has to compare every neighbour pair.

**Conclusion:** use `sum_formula` (with `u64`!) or `xor_trick`. Both are O(n) time, O(1) memory, and
read the data in order so they're limited by memory bandwidth. `src/main.rs` (the CSES submission) uses `sum_formula`.

## Bugs I hit along the way

1. **`u32` overflow in `sum_formula`.** First version computed `n * (n + 1) / 2` in `u32`. For n = 200 000
   that's 40 000 200 000 before dividing, way over `u32::MAX`. In debug (`cargo test`) Rust panics with
   "attempt to multiply with overflow". In release it silently wraps and gives a **wrong answer**, so
   on CSES it would just fail. Fixed by doing the math in `u64`.
2. **Sort benchmark was lying.** First version of the bench did `let mut v = input.clone()` once and then
   `b.iter(|| sort_scan(&mut v, n))`. After the first iteration `v` is sorted, so every other
   iteration was sorting already sorted data and showed about 80 µs instead of the real 2.5 ms. Fixed with
   `iter_batched`, which clones a fresh copy before each run and doesn't count the clone in the time.
3. **`xor_trick` was 6x slower than `sum_formula`.** Caused by `for v in 1..=n`. Rust's inclusive range
   needs an extra check at the end (so it doesn't overflow when `n == u32::MAX`), and that check
   stops LLVM from vectorizing the loop. Changing it to `1..n + 1` took it from ~120 µs to ~21 µs at
   n = 200 000. I tested this separately: only the `1..=n` loop was 118 µs, the `1..n+1` version was 21 µs.
