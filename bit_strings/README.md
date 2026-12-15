# Bit Strings (CSES 1617)

Task: https://cses.fi/problemset/task/1617

Count the bit strings of length n (1 <= n <= 10^6), modulo 10^9 + 7. Each of the n positions is 0 or 1, so
the answer is 2^n mod (10^9 + 7).

```
cargo test -p bit_strings
cargo run --release -p bit_strings      # type n, then Enter
cargo bench -p bit_strings --bench bit_strings
```

## The algorithms

**1. `linear_mod`**: start at 1, multiply by 2 n times, take `% MOD` after every step so the number stays small.

**2. `linear_sub`**: same loop, but instead of `%` it subtracts MOD when the value goes over. Since x < MOD
before doubling, 2x < 2·MOD, so one subtraction is always enough.

**3. `fast_pow`** (exponentiation by squaring): write n in binary, e.g. 13 = 1101₂, so
2^13 = 2^8 · 2^4 · 2^1. Keep squaring the base (2, 2^2, 2^4, 2^8, ...) and multiply it into the result
when the current bit of n is 1. Both factors are < MOD ≈ 10^9, so the product is < 10^18 and fits in `u64`
(max ≈ 1.8·10^19), then it gets reduced with `% MOD`.

## Complexity

| algorithm    | time     | extra space |
|--------------|----------|-------------|
| `linear_mod` | O(n)     | O(1)        |
| `linear_sub` | O(n)     | O(1)        |
| `fast_pow`   | O(log n) | O(1)        |

For n = 10^6: 1 000 000 loop steps for the linear ones vs 20 steps for fast_pow (2^20 > 10^6).

## Benchmark setup

Criterion, `benches/bit_strings.rs`. n = 10, 1 000, 100 000, 1 000 000 (CSES max). Every algorithm on every
n. n goes through `black_box` (see "Bugs I hit" for why that matters here).

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| n | linear_mod | linear_sub | fast_pow |
|---|---:|---:|---:|
| 10 | 8.84 ns | 3.51 ns | 4.99 ns |
| 1000 | 2.76 µs | 749 ns | 17.2 ns |
| 100000 | 269 µs | 73.1 µs | 28.5 ns |
| 1000000 | 2.7 ms | 730 µs | 38.4 ns |

Time per loop step: linear_mod ≈ 2.7 ns (≈ 6 CPU cycles at 2.3 GHz), linear_sub ≈ 0.73 ns (≈ 1.7 cycles),
fast_pow ≈ 1.9 ns per bit of n.

## Interpretation

**fast_pow wins by a mile once n is big:** 38 ns vs 0.73 ms at n = 10^6, ~19 000x faster. That's just the
O(log n) vs O(n): 20 loop steps instead of a million. Doubling n adds one step to fast_pow
(28.5 ns -> 38.4 ns going from 10^5 to 10^6 is only ~3 extra bits) but doubles the linear ones.

**At n = 10 linear_sub is fastest** (3.5 ns vs 5 ns). With only 10 steps, fast_pow's per-step cost
(a 64-bit multiply and a modulo by 10^9+7 each time) is more than linear_sub's (a shift and a compare). Big-O
only tells you what happens for large n.

**Memory and cache don't matter here, and that's the interesting part.** None of the three functions
reads or writes memory inside the loop: the whole state is 1-3 numbers that stay in CPU registers. There's
nothing to cache, no allocations, no cache misses. So the speed is only decided by **how many instructions
run and how long each one has to wait for the one before**.

**Why linear_mod is ~3.7x slower than linear_sub (same O(n)):** every step needs the result of the step before
(a dependency chain), so the CPU can't overlap steps and the time per step is the *latency* of the
instructions in the chain. `x * 2 % MOD`: the compiler doesn't use the slow divide instruction for `%` by a
constant, it turns it into a multiply by a "magic number" + shifts + a subtract, but that's still a
chain of ~6 cycles. `linear_sub` is a shift (doubling), a compare and a conditional subtract, which is about
2 cycles. Same algorithm, cheaper instructions in the critical path.

**Conclusion:** `fast_pow` (used in `src/main.rs`). For a single power of 2 you could also precompute nothing
and still be done in ~40 ns.

## Bugs I hit along the way

1. **`u32` overflow in fast_pow.** First version did fast_pow in `u32` (MOD fits in u32, so I thought the
   numbers would too). But `base * base` is up to (10^9)^2 = 10^18 *before* the `% MOD`, and `u32` stops at
   ~4.29·10^9. The base goes 2, 4, 16, 256, 65 536, and squaring 65 536 is already 2^32, one too many. The loop
   does that squaring as soon as n has 5 bits (n ≥ 16), so the debug build panicked with "attempt to multiply
   with overflow" in the tests from n = 16. The release build wraps around instead, and the answer is wrong for
   every n ≥ 32 (that's when the broken base actually gets used). Fixed by doing the multiplication in `u64`.
2. **Benchmark measured nothing for small n.** The first version of the bench wrote every case with a
   literal: `group.bench_function("fast_pow/1000", |b| b.iter(|| fast_pow(1_000)))`. Because the compiler can
   see the constant, it is allowed to run the function *at compile time* and the benchmark just returns the
   stored answer. The results gave it away: about **135 picoseconds** (less than one clock cycle, nothing real
   takes that little) for all three algorithms at n = 10, and for fast_pow at n = 1 000 and 100 000 as well.
   fast_pow looked like it took constant time. The long linear loops were not precomputed (the compiler gives up
   on loops that long), so those numbers looked normal, which makes this easy to miss. Fixed by using
   `bench_with_input` and passing n through `black_box(n)`, which hides the value from the optimizer. This is
   exactly the "compiler deception" problem from the benchmarking notes.
