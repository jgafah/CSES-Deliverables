# Creating Strings (CSES 1622)

Task: https://cses.fi/problemset/task/1622

Given a string of length n ≤ 8 (letters a-z), print how many different strings you can make by reordering
its letters, and then all of them in alphabetical order. Letters can repeat, so "aab" has only 3 answers
(aab, aba, baa) and not 3! = 6. In general the count is n! / (c₁! · c₂! · ...) where cᵢ are the letter counts.

```
cargo test -p creating_strings
cargo run --release -p creating_strings      # type the string, then Enter
cargo bench -p creating_strings --bench creating_strings
```

## The algorithms

**1. `recursive_set`**: generate all n! orderings with recursion (swap a letter into position k, recurse on
k+1, swap back), and insert each one into a `BTreeSet<String>`. The set removes the duplicates and keeps
everything sorted.

**2. `next_permutation`** (the same algorithm as C++ `std::next_permutation`): sort the letters to get the
smallest string, then repeatedly step to the next bigger one:
1. find the rightmost i with a[i] < a[i+1] (everything to the right of i is decreasing; if there is no
   such i we are at the biggest string and stop),
2. find the rightmost j with a[j] > a[i] and swap them,
3. reverse everything after i (it was decreasing, now it's the smallest possible).
Because it compares with < and > (not ≤), equal letters are never swapped with each other, so every
distinct string is produced exactly once and already in order.

**3. `count_backtrack`**: count the letters, then build the string position by position, trying letters
'a' to 'z' that still have copies left. A letter is only tried once per position, so no duplicates, and
trying them in order gives sorted output for free.

## Complexity

n! = number of orderings, k = number of distinct answers (k ≤ n!).

| algorithm          | time | extra space |
|--------------------|------|-------------|
| `recursive_set`    | O(n! · n · log k): all n! orderings, each one copied and inserted into a tree | O(k · n) set + O(n) recursion |
| `next_permutation` | O(k · n) | O(n) working array (+ the output) |
| `count_backtrack`  | O(k · n · 26) roughly (26 letters checked at each level) | O(n) + 26 counters (+ the output) |

The important difference: recursive_set's cost depends on **n!**, the other two on **k**. For
"aaaaaaaa", n! = 40 320 but k = 1.

## Benchmark setup

Criterion, `benches/creating_strings.rs`. Every algorithm on: "aabac" (CSES example, 20 answers),
"abcdefgh" (40 320), "aabbccdd" (2 520), "aaaabbbb" (70), "aaaaaaaa" (1).

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| input (answers) | recursive_set | next_permutation | count_backtrack |
|---|---:|---:|---:|
| aabac (20) | 5.14 µs | 797 ns | 1.3 µs |
| abcdefgh (40320) | 7.68 ms | 1.83 ms | 3.12 ms |
| aabbccdd (2520) | 5.47 ms | 116 µs | 221 µs |
| aaaabbbb (70) | 2.23 ms | 2.9 µs | 5.52 µs |
| aaaaaaaa (1) | 1.33 ms | 58.3 ns | 138 ns |

## Interpretation

**recursive_set does the same 40 320 orderings no matter what.** For "aaaaaaaa" it still builds 40 320
Strings and inserts all of them into the set just to end up with one: 1.33 ms vs 58 ns for next_permutation
(about 23 000x slower). Its time only drops a bit for repeated letters because inserting a duplicate is
cheaper than inserting a new string.

**Memory impact of recursive_set:** every ordering becomes a new heap-allocated `String` (malloc + free
for each duplicate). The `BTreeSet` stores the Strings in tree nodes, and each String is only a pointer
to its bytes somewhere else on the heap. To insert, the tree compares the new string with ~log k others,
and each compare has to follow a pointer to a different heap location (pointer chasing). With 40 320 strings
that's a couple of MB spread around the heap, bigger than L2, so those compares cause cache misses.
Even when there are no duplicates (abcdefgh) it is ~4x slower than next_permutation.

**next_permutation is the fastest** on every input. It works in place on one 8-byte array that never
leaves L1. Each step is a couple of short scans and a swap, and on average only the last few letters change
(the reverse is usually 1-2 elements). Its output is generated already sorted, so no tree and no sorting.
At 40 320 answers it's about 45 ns per string, and most of that is allocating the output `String` itself
(the output format makes us store k separate strings).

**count_backtrack is ~2x slower than next_permutation** with the same O(k · n) idea. Every level of the
recursion loops over all 26 letters to find the ones with copies left (most are 0), and there's the
function call overhead at each level. next_permutation only touches the letters that actually exist. Both
are still tiny compared to recursive_set when letters repeat.

**Conclusion:** next_permutation is the fastest; `src/main.rs` uses count_backtrack because it's the
easiest to explain and is still far faster than needed (the full 40 320 case takes ~3 ms).

## Bugs I hit along the way

1. **Duplicates.** First version of `recursive_set` collected all n! orderings into a `Vec` and sorted it,
   but didn't remove duplicates. For the CSES example "aabac" it printed 120 strings instead of 20 (the two a's
   swapped with each other give the same string). Fixed by collecting into a `BTreeSet`, which sorts *and*
   removes duplicates. The other two algorithms never create duplicates in the first place, which is the
   real reason they are faster.
