# Sum of Two Values (CSES 1640)

Task: https://cses.fi/problemset/task/1640

Given n ≤ 2·10^5 numbers (each ≤ 10^9) and a target x ≤ 10^9, find two **different positions** whose values add
up to x, or print IMPOSSIBLE.

```
cargo test -p sum_of_two_values
cargo run --release -p sum_of_two_values      # type "n x", Enter, the numbers, Enter
cargo bench -p sum_of_two_values --bench sum_of_two_values
```

## The algorithms

**1. `brute_force`**: try every pair i < j.

**2. `two_pointers`**: make (value, original position) pairs and sort them by value. Put one pointer at the
smallest value and one at the biggest. If their sum is too small, move the left one up (the only way to make
the sum bigger); too big, move the right one down; equal, done.

**3. `hash_map`**: one pass with a `HashMap<value, position>`. For each a[i], first look up x - a[i] among
the values *before* it; if it's there we have the pair. Then insert a[i]. (Lookup first, insert second,
see "Bugs I hit".)

The values go up to 10^9, so a sum can be 2·10^9: that fits in `u32` (max ≈ 4.29·10^9) but would overflow
an `i32` (max ≈ 2.15·10^9). `x - a[i]` is only computed when a[i] < x so it can't go below zero.

## Complexity

| algorithm      | time | extra space |
|----------------|------|-------------|
| `brute_force`  | O(n²) | O(1) |
| `two_pointers` | O(n log n) (sorting), the scan itself is O(n) | O(n): n pairs of 16 bytes |
| `hash_map`     | O(n) expected | O(n): the hash table |

## Benchmark setup

Criterion, `benches/sum_of_two_values.rs`, input through `black_box`. All inputs have **no answer**
(all values even, x odd), so every algorithm has to do its full amount of work; with an answer at positions
1 and 2 they would all be instant and the benchmark would say nothing. n = 100, 1 000, 10 000, 200 000 (CSES
max). Every algorithm on every n; for n = 200 000 the group uses 10 samples with a 60 s budget because a single
brute force run takes seconds.

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| n | brute_force | two_pointers | hash_map |
|---|---:|---:|---:|
| 100 | 2.46 µs | 1.42 µs | 1.86 µs |
| 1000 | 181 µs | 16.3 µs | 15.9 µs |
| 10000 | 14 ms | 214 µs | 179 µs |
| 200000 | **6.77 s** | 5.96 ms | 4.3 ms |

## Interpretation

**brute_force would fail CSES (6.8 s > 1 s limit) at the max size**, while both others take ~5 ms. Going from
n = 10 000 to 200 000 (20x more numbers) brute force gets ~480x slower (20² = 400, plus the data no longer being
in L1), the others ~25-30x.

**But brute force is surprisingly fast per pair:** 2·10^10 pairs in 6.77 s is ~0.34 ns per pair, about one
clock cycle. The inner loop is tiny (load a[j], add, compare, increment, loop) and reads the array strictly
in order, so the hardware prefetcher always has the next cache line ready (800 KB array, fits in L2) and the
CPU can run the loop at about one iteration per cycle. It's the *number* of pairs that kills it, not the
memory. At n = 100 it is even competitive (2.5 µs vs 1.4 µs) because it doesn't allocate anything.

**hash_map vs two_pointers:**
- two_pointers has to sort: O(n log n) comparisons with branches that are basically random (unpredictable),
  and it moves 16-byte (value, position) pairs around. At n = 200 000 that's 3.2 MB of pairs, bigger than the
  2 MiB L2, so the sort's passes keep going out to L3. The two-pointer scan afterwards is cheap and cache
  friendly (both ends read in order).
- hash_map does one lookup and one insert per number, O(n) in total, but each one costs a **SipHash**
  computation (Rust's default hasher, made to be safe against attacks rather than fast) and a jump to a
  **random place** in the table. The table for 200 000 entries is a few MB, so at the max size most of those
  random accesses miss L1/L2. Random access is the worst pattern for the cache, but there are only ~2 of them
  per number, versus log₂(200 000) ≈ 18 levels of sorting work.
- Result: hash_map wins at the big sizes (4.3 vs 6.0 ms) and they're about equal at 1 000. At n = 100 sorting
  ~100 elements with insertion-sort-like code is cheaper than hashing 100 times.

**Conclusion:** hash_map is the fastest at the CSES size; `src/main.rs` uses two_pointers because it doesn't
depend on the hasher and its worst case is guaranteed O(n log n) (a hash table can degrade if many values
collide). Both are ~200x under the time limit.

## Bugs I hit along the way

1. **A number paired with itself.** First version of `hash_map` inserted a[i] into the map and *then* looked
   up x - a[i]. If x = 2·a[i], the lookup finds the value we just inserted, at the same position, and answers
   "i i". For input `[4]` with x = 8 it printed `1 1` instead of IMPOSSIBLE. The `same_value_twice` test caught
   it. Fixed by looking up first and inserting after, so the map only contains positions before i.
