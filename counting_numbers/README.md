# Counting Numbers (CSES 2220)

Task: https://cses.fi/problemset/task/2220

Count the integers between a and b (0 ≤ a ≤ b ≤ 10^18) that have no two equal neighbouring digits.
121 counts, 112 doesn't.

```
cargo test -p counting_numbers
cargo run --release -p counting_numbers      # type a and b, then Enter
cargo bench -p counting_numbers --bench counting_numbers
```

## The algorithms

The range can contain 10^18 numbers, so checking them one by one is impossible. The standard trick:
let f(N) = how many good numbers are in [0, N]. Then the answer is **f(b) - f(a - 1)**, and if a = 0 the
answer is just f(b).

**1. `brute_force`**: go through every number from a to b and check its digits (`% 10`, `/ 10`). Only for
small ranges and for testing.

**2. `digit_dp`** (digit dynamic programming): build the numbers ≤ N digit by digit from the left. The state
is (position, previous digit, tight). "Tight" means everything so far is equal to N's prefix, so the next
digit can't be bigger than N's digit there; once we go below N at some position, the rest is free. Leading
zeros are tracked as "no previous digit yet" so that e.g. 0 then 5 is just the number 5. The results for the
non-tight states are stored in a memo table (19 positions × 11 "previous digit" values) so each is
computed once.

**3. `direct`** (counting with a formula, no table): for N with k digits,
- every good number with fewer digits: 1 (for 0) + 9 + 9² + ... + 9^(k-1). (The first digit has 9 choices,
  1-9. Each next digit has 9 choices: anything except the previous digit.)
- good k-digit numbers smaller than N: walk through N's digits. At position i, any digit x smaller than N's
  digit (and not equal to the previous digit, and not 0 at the first position) can be followed by *any* good
  tail: that's 9^(k-1-i) numbers. If N itself has two equal neighbours at position i, stop: nothing after
  that can still match N's prefix.
- +1 for N itself if it is good.

## Complexity

D = number of digits (≤ 19).

| algorithm     | time | extra space |
|---------------|------|-------------|
| `brute_force` | O((b - a) · D) | O(1) |
| `digit_dp`    | O(D · 11 · 10) per bound ≈ 2 000 steps | O(D · 11) memo table + O(D) recursion |
| `direct`      | O(D · 10) per bound ≈ 190 steps | O(D) digits + 20 powers of 9 on the stack |

## Benchmark setup

Criterion, `benches/counting_numbers.rs`, a and b through `black_box`. digit_dp and direct run on every case;
brute force only where the range is ≤ 10^6 numbers (for [0, 10^18] it would take about 190 years at the
measured ~6 ns per number).

Cases: 123..321 (CSES example), 0..10^4, 0..10^6, 0..10^18 (biggest possible), and a big random range
123456789012345678..987654321098765432 (two non-zero bounds, so f is computed twice).

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| case | brute_force | digit_dp | direct |
|---|---:|---:|---:|
| example 123..321 | 713 ns | 885 ns | 85.4 ns |
| 0..10^4 | 48.3 µs | 1.01 µs | 37.2 ns |
| 0..10^6 | 5.89 ms | 2.34 µs | 44.7 ns |
| 0..10^18 | — | 5.97 µs | 53.5 ns |
| big random | — | 13.4 µs | 188 ns |

## Interpretation

**brute_force grows with the size of the range, the other two with the number of digits.** From 10^4 to
10^6 numbers brute force goes 48 µs -> 5.9 ms (100x), while digit_dp and direct barely move. For 10^18 only
the digit methods are possible at all.

**For the tiny CSES example, brute force (713 ns) beats digit_dp (885 ns):** there are only 199 numbers to
check, and digit_dp has setup costs (see below). Big-O wins only when the input is big.

**direct is ~100x faster than digit_dp** even though both are "O(digits)". Reasons, mostly memory:
- digit_dp allocates on the heap for every bound: the decimal string (`to_string`), the digits `Vec`, and the
  memo table `Vec` (19 × 11 × 8 bytes ≈ 1.7 KB, which also has to be filled with the "not computed" marker
  first). Allocation and initialisation are a big part of a few-microsecond function.
- digit_dp recurses: one function call per (state, digit) pair it explores, with arguments and a stack frame
  each time, and it looks up / writes the memo table in memory on every call.
- direct is two plain loops over ≤ 19 digits × ≤ 10 choices, with a 20-entry table of powers of 9 on the
  stack. Everything stays in registers and L1, no recursion, and only the `to_string` + digits allocation.

Everything here is tiny (≤ 2 KB of data), so it all sits in L1 and there are no cache misses; the
difference is the number of instructions, calls and allocations.

**big random vs 0..10^18:** both bounds are non-zero, so f is computed twice (f(b) and f(a-1)), which
roughly doubles digit_dp's time (5.97 -> 13.4 µs) and the more varied digits make direct do more work in its
inner loop too (53 -> 188 ns).

**Conclusion:** `direct` (used in `src/main.rs`). digit_dp is the general technique that works for many
"count numbers with property X" problems; direct is faster but only works because this property has a
simple formula (9 choices per digit).

## Bugs I hit along the way

1. **a = 0 broke the subtraction.** The first version computed `f(b) - f(a - 1)` directly. With `u64`, when a = 0,
   `a - 1` underflows: in debug `cargo test` panicked with "attempt to subtract with overflow", in release it
   wraps around to 18 446 744 073 709 551 615 and gives a wrong answer. a = 0 is allowed by the problem. Fixed with a
   small `range` helper: if a == 0 the answer is just f(b).
2. **direct overcounted when N itself has equal neighbours.** First version of `count_direct` added the
   "smaller digit" counts for every position of N, even after N's prefix already had two equal digits next to
   each other. Smallest example: N = 111. The prefix "11" is already bad, but at the last digit it still added
   the number 110 (x = 0 is smaller than 1 and differs from the previous digit), which also starts with "11".
   (N = 11 itself happened to come out right, because there was no position after the bad pair.) The test
   that compares f(N) with brute force for every N up to 20 000 caught it at N = 111. Fixed by stopping as
   soon as N's prefix has two equal neighbours.
