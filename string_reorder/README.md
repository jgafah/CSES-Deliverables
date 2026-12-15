# String Reorder (CSES 1743)

Task: https://cses.fi/problemset/task/1743

Reorder the letters (A-Z, n ≤ 10^6) so that no two neighbours are the same letter. Out of all valid
orders, print the alphabetically smallest one, or -1 if there is none.

**Key fact:** m letters can be arranged with no equal neighbours exactly when no letter appears more than
⌈m/2⌉ = (m + 1) / 2 times. The most common letter needs another letter after each of its copies (except
possibly the last one), so it can take at most every other position.

```
cargo test -p string_reorder
cargo run --release -p string_reorder      # type the string, then Enter
cargo bench -p string_reorder --bench string_reorder
```

## The algorithms

Both fast ones are **greedy**: to get the smallest string, put the smallest possible letter at position 0,
then the smallest possible at position 1, and so on. The hard part is "possible": a letter might be allowed
right now but make the rest impossible (e.g. "AAB": starting with B leaves "AA", which fails).

**1. `greedy_check`**: at every position try letters A..Z (not the previous one). Tentatively remove the
letter, then check the key fact on what's left: is the max count of the remaining letters ≤ (left + 1) / 2?
If yes, keep it; if no, put it back and try the next letter.

**2. `greedy_forced`**: no trial and error. With m letters left (including this position):
- if m is odd and some letter has exactly (m + 1) / 2 copies, that letter *must* go on every other position
  starting now, so it is **forced**.
- otherwise any letter keeps the rest possible, so take the smallest one that isn't the previous letter.
(It can be shown that the forced letter is never equal to the previous letter, and that these two cases cover
everything; the brute force tests confirm it on every small input.)

**3. `brute_force`** (only for n ≤ 10, used to test the other two): go through all distinct orderings in
alphabetical order (next_permutation) and return the first one without equal neighbours.

## Complexity

| algorithm       | time | extra space |
|-----------------|------|-------------|
| `greedy_check`  | O(26 · 26 · n) worst case: up to 26 candidates per position, each check scans 26 counts | 26 counters + output |
| `greedy_forced` | O(26 · n): one scan of the 26 counts per position | 26 counters + output |
| `brute_force`   | O(n! · n) worst case | O(n) |

## Benchmark setup

Criterion, `benches/string_reorder.rs`, inputs through `black_box`. The two greedy algorithms run on every
case; brute force only on the 10-letter cases (at n = 1000 it would need up to 1000! steps).

- `example/10`: HATTIVATTI (CSES example)
- `random26/10`, `random26/1000`, `random26/1000000`: random letters A-Z
- `two_letters/10`: random A/B string "BBBBBBBBBA", which is impossible (-1)
- `two_letters/1000000`: exactly 500 000 A's and 500 000 B's shuffled (answer must alternate ABAB...)
- `half_z/1000000`: 500 000 Z's + 500 000 random other letters, so Z is at the limit and gets forced on every
  other position

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| case | greedy_check | greedy_forced | brute_force |
|---|---:|---:|---:|
| example/10 | 278 ns | 174 ns | 3.4 µs |
| random26/10 | 263 ns | 278 ns | 55.3 µs |
| two_letters/10 (impossible) | 37.5 ns | 33.9 ns | 79.1 ns |
| random26/1000 | 26.6 µs | 20.2 µs | — |
| random26/1000000 | 27 ms | 21.9 ms | — |
| two_letters/1000000 | 21 ms | 11.3 ms | — |
| half_z/1000000 | 139 ms | 10.5 ms | — |

## Interpretation

**On random input the two greedies are close** (27 vs 22 ms): the first candidate letter almost always
passes the check, so greedy_check only pays for one extra 26-wide max scan per position.

**half_z is where they split: greedy_check gets 13x slower** (139 ms vs 10.5 ms). Z is forced on every other
position, and greedy_check doesn't know that: it tries A, B, C, ... first, and every one of them fails the
check, so for those positions it does up to 25 × (remove, scan 26 counts, put back) before it reaches Z.
That is the O(26 · 26 · n) worst case actually happening. greedy_forced sees the forced letter in the same
single scan it already does, so its time even *drops* (fewer letters to compare).

**two_letters:** greedy_check is ~2x slower: every position where the previous letter was A, it has to
skip A, and each candidate costs a full scan. greedy_forced does one scan per position regardless.

**Memory and cache:** the state is 26 counters (208 bytes) that stay in L1 for the whole run, the input is
read once to count and the output is written once, both strictly in order. So there are basically no cache
misses; the time is pure CPU work in the 26-letter loops (≈ 22 ns per position = ~50 cycles for
greedy_forced), including branch mispredictions in the "is this letter allowed?" checks. A faster version
would keep track of the max count instead of rescanning 26 counters every time.

**brute_force** is only usable for tiny n: 55 µs for 10 random letters, and it grows like n!. Its job is
to be obviously correct so the tests can compare against it (every A/B/C string up to length 7 plus 400
random ones).

**Conclusion:** `greedy_forced` (used in `src/main.rs`), at most ~22 ms for n = 10^6 on any input.

## Bugs I hit along the way

1. **Rounding down instead of up in the check.** First version of `greedy_check` tested
   `max <= left / 2`. That is ⌊left/2⌋, but the limit is ⌈left/2⌉ = (left + 1) / 2. When `left` is odd, a letter
   that is exactly at the limit was rejected, even though it fits. Example: "AAABB" -> the right answer is
   ABABA, but after "AB" the remaining letters "AAB" (A has 2 of 3, allowed) were rejected and the function
   returned -1. The small cases test and the brute force test caught it. Fixed with `left.div_ceil(2)`.
