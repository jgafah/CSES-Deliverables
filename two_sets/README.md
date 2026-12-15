# Two Sets (CSES 1092)

Task: https://cses.fi/problemset/task/1092

Split the numbers 1..=n (n ≤ 10^6) into two sets with the same sum, print them, or print NO.

The total is n(n+1)/2. It must be even to split it, and that happens exactly when **n % 4 == 0 or n % 4 == 3**.
(n(n+1) has to be divisible by 4: either n is, or n+1 is.) If it's even, a split always exists.

```
cargo test -p two_sets
cargo run --release -p two_sets      # type n, then Enter
cargo bench -p two_sets --bench two_sets
```

## The algorithms

**1. `greedy_mark`**: target = total / 2. Go from n down to 1; if i still fits in what's left of the target, mark
it as taken and subtract it. Then a second loop over 1..=n puts marked numbers in set 1 and the rest in set 2.
Why the greedy always works: we take n, n-1, n-2, ... until the remaining target is smaller than the next i.
At that point the remaining target r < i, so r itself is a number we haven't used yet and we take it
when we get down to it. So we always hit exactly 0.

**2. `greedy_direct`**: the same greedy, but pushes each i straight into set 1 or set 2 in the same loop
(one pass, no marking array), and allocates both Vecs with enough capacity up front.

**3. `pattern`**: no searching at all. Any 4 consecutive numbers k, k+1, k+2, k+3 split evenly because
k + (k+3) = (k+1) + (k+2). So:
- n % 4 == 0: cut 1..=n into blocks of 4.
- n % 4 == 3: {1, 2} vs {3} is balanced (3 = 3), then blocks of 4 starting at 4.

## Complexity

| algorithm       | time | extra space (besides the output) | passes over 1..=n |
|-----------------|------|----------------------------------|-------------------|
| `greedy_mark`   | O(n) | O(n): n+1 bools (1 byte each) | 2 |
| `greedy_direct` | O(n) | O(1) | 1 |
| `pattern`       | O(n) | O(1) | 1 (4 numbers per step) |

The output itself is n numbers (4 MB of `u32` for n = 10^6), so nothing can be better than O(n).
Note: the total for n = 10^6 is 500 000 500 000, way more than `u32` can hold, so `total()` computes it in `u64`.

## Benchmark setup

Criterion, `benches/two_sets.rs`, n through `black_box`. Every algorithm on every case:
n = 7 (CSES example), 1 000, 100 000, 999 999 (n % 4 == 3), 1 000 000 (n % 4 == 0, CSES max), and
999 998 (impossible, answer NO).

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| n | greedy_mark | greedy_direct | pattern |
|---|---:|---:|---:|
| 7 | 55.4 ns | 29.6 ns | 24 ns |
| 1000 | 2.37 µs | 825 ns | 648 ns |
| 100000 | 142 µs | 70.2 µs | 55.8 µs |
| 999999 | 1.58 ms | 721 µs | 743 µs |
| 1000000 | 1.63 ms | 748 µs | 602 µs |
| 999998 (NO) | 2.1 ns | 2.84 ns | 2.04 ns |

Per number at n = 10^6: greedy_mark ≈ 1.6 ns, greedy_direct ≈ 0.75 ns, pattern ≈ 0.6 ns.

## Interpretation

**All three are O(n) and all are fast enough** (under 2 ms for the max input), but `greedy_mark` is about
**2x slower** than the other two, and that's all memory:

- It allocates and zeroes an extra `n + 1` byte array (1 MB for n = 10^6), writes to it in the first pass and
  reads it back in the second pass. That's 2 extra MB of memory traffic.
- It walks 1..=n twice instead of once.
- Its two output Vecs start empty (`Vec::new()`) and grow by doubling. Every time a Vec is full it
  allocates a bigger block and **copies everything over**, so over the whole run about twice the final data
  gets copied. `greedy_direct` and `pattern` use `Vec::with_capacity`, so the space is there from the start
  and each push is just a write.

**`pattern` vs `greedy_direct`:** very close. The greedy has an `if` per number, but the branch is very
predictable (it's "true" for a block of big numbers and then "false" for almost everything after), so the
branch predictor gets it right almost always. `pattern` has no data-dependent branch at all and writes 4
numbers per loop step, which is why it's usually a bit faster (602 vs 748 µs at 10^6). At 999 999 they are
basically equal (within noise on this VM).

**Cache behaviour:** all three write their output strictly in order (sequential writes), which is the
best case: the CPU fills whole 64-byte cache lines (16 numbers each) and the prefetcher keeps up. The time
per number barely changes from n = 10^5 (output 400 KB, fits in L2) to n = 10^6 (output 4 MB, does not
fit in the 2 MiB L2): pattern goes from 0.56 to 0.60 ns per number. Sequential writes stream to L3/RAM
fine. The extra cost in greedy_mark is not cache misses, it's simply *more bytes moved* (extra array +
copying while growing).

**Impossible case:** all three just check n % 4 / the parity of the total and return, ~2 ns.

**Conclusion:** `pattern` (used in `src/main.rs`). Lesson: preallocate when you know the size, and don't
add a second pass/array if one pass can do it.

## Bugs I hit along the way

1. **Wrong start for the n % 4 == 3 pattern.** First version handled {1, 2} vs {3} and then started the
   blocks of 4 at **3** instead of 4. So 3 ended up in both sets, the last block went past n, and the sums didn't
   match. The test `possible_exactly_when_n_mod_4_is_0_or_3` (checks every n up to 2000 for a valid split)
   caught it straight away for n = 3, 7, 11, .... Fixed: the blocks start right after the part we already
   handled, at 4.
