# Palindrome Reorder (CSES 1755)

Task: https://cses.fi/problemset/task/1755

Reorder the letters (A-Z, up to 10^6 of them) so the string becomes a palindrome, or print NO SOLUTION. Any
valid palindrome is accepted.

A palindrome is possible exactly when **at most one letter appears an odd number of times**: every letter
needs a partner on the other side, except one letter that can sit in the middle.

```
cargo test -p palindrome_reorder
cargo run --release -p palindrome_reorder      # type the string, then Enter
cargo bench -p palindrome_reorder --bench palindrome_reorder
```

## The algorithms

**1. `count_array`**: count the letters in a `[usize; 26]` array (`count[c - 'A'] += 1`). If more than one
count is odd -> NO SOLUTION. Otherwise: left half = each letter `count / 2` times in order, then the
leftover copy of the odd letter (if any), then the left half reversed.

**2. `hash_map`**: same thing, but the counting is done with a `HashMap<u8, usize>` instead of an array.

**3. `sort_pairs`**: copy and sort the letters, so equal letters are next to each other. Walk through two
at a time: two equal letters = one letter for the left half; a letter without a partner becomes the middle
(only allowed once).

## Complexity

| algorithm     | time       | extra space |
|---------------|------------|-------------|
| `count_array` | O(n)       | O(1) for counting (26 counters = 208 bytes) + output |
| `hash_map`    | O(n) expected | O(1) for counting (≤ 26 entries) + output |
| `sort_pairs`  | O(n log n) | O(n): sorted copy + half + output |

## Benchmark setup

Criterion, `benches/palindrome_reorder.rs`, input through `black_box`. Every algorithm on every case:

- `possible/1000`, `possible/100000`, `possible/1000000`: random letters A-Z that *can* form a palindrome
  (made by mirroring a random half and shuffling)
- `one_letter/1000000`: "AAAA...A"
- `impossible/1000000`: completely random A-Z (answer: NO SOLUTION)

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| case | count_array | hash_map | sort_pairs |
|---|---:|---:|---:|
| possible/1000 | 1.05 µs | 11 µs | 10.2 µs |
| possible/100000 | 125 µs | 1 ms | 823 µs |
| possible/1000000 | 1.06 ms | 11.8 ms | 8.07 ms |
| one_letter/1000000 | 2.63 ms | 8.01 ms | 830 µs |
| impossible/1000000 | 645 µs | 8.4 ms | 8.01 ms |

## Interpretation

**count_array is ~10x faster than hash_map with the same O(n).** Both look up a counter for every letter,
but:
- the array lookup is one subtraction and one memory access, the 26 counters are 208 bytes and sit in
  L1 cache the whole time.
- the HashMap first has to **hash** the byte (Rust's default hasher is SipHash, which is designed to be
  hard to attack, not to be fast: many instructions per hash), then find the bucket and compare keys. The
  table is also tiny and stays in L1, so the difference isn't cache misses, it's ~10x more work per letter.

**sort_pairs is ~8x slower than count_array** because sorting 10^6 bytes is O(n log n) and moves the data
around many times (quicksort partitions the array over and over), while counting reads each byte once.
It also needs an extra 1 MB copy of the input (sorting would otherwise destroy it).

**The interesting case: one letter.**
- **count_array gets 2.5x SLOWER** (1.06 ms -> 2.63 ms) even though the work is identical. Every letter is an
  'A', so every `count[0] += 1` writes to the **same memory location** that the previous step just wrote.
  The CPU has to wait for the previous add to finish storing before it can load the value again
  (store-to-load forwarding, a few cycles each time), so the million increments become one long dependency
  chain. With random letters, consecutive increments usually hit *different* counters, so the CPU can run
  several of them at the same time. Same code, same cache, different memory access pattern -> 2.5x.
  (A fix would be to count into several separate count arrays and add them at the end.)
- **sort_pairs gets 10x faster** (8 ms -> 0.83 ms): Rust's `sort_unstable` (pattern-defeating quicksort)
  notices that the input is already sorted (all equal) and finishes in one pass.
- hash_map gets a bit faster (always the same bucket, perfectly predicted branches) but still pays the hash.

**Impossible case:** count_array only counts and then stops (645 µs, about 0.65 ns per letter: this is the
pure counting speed). sort_pairs still has to sort before it notices.

**Conclusion:** `count_array` (used in `src/main.rs`). When keys are a small dense range (26 letters), a
plain array is the best "hash map": no hashing, and it lives in L1.

## Bugs I hit along the way

1. **Lost copies of the odd letter.** First version handled the odd-count letter by putting it only in the
   middle and skipping it when building the halves. That works if the odd letter appears once, but if it
   appears 3, 5, ... times the extra copies were lost: "AAA" became "A". The odd letter with count k still needs (k-1)/2 copies on
   each side; `k / 2` already gives exactly that for odd k, so the fix was to *not* skip it in the halves
   loop. The `small_cases` test ("AAA") and the brute force test caught it.
