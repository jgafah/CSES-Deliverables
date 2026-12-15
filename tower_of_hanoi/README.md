# Tower of Hanoi (CSES 2165)

Task: https://cses.fi/problemset/task/2165

Move n disks (n ≤ 16) from stack 1 to stack 3 using stack 2, never putting a bigger disk on a smaller one,
using the minimum number of moves. Print the number of moves (always 2^n - 1) and then each move as
"from to".

```
cargo test -p tower_of_hanoi
cargo run --release -p tower_of_hanoi      # type n, then Enter
cargo bench -p tower_of_hanoi --bench tower_of_hanoi
```

## The algorithms

**1. `recursive`**: the textbook one. To move n disks A -> C: move n-1 disks A -> B, move the biggest disk
A -> C, move the n-1 disks B -> C. Moves: T(n) = 2·T(n-1) + 1 = 2^n - 1.

**2. `bit_trick`**: every move can be computed straight from its number m (1-based) with stacks 0, 1, 2:
`from = (m & (m-1)) % 3`, `to = ((m | (m-1)) + 1) % 3`. No recursion and nothing to remember between moves.
This formula moves the tower to stack 2 when n is odd and to stack 1 when n is even, so for even n we swap
the labels of stacks 1 and 2 (see "Bugs I hit").

**3. `simulate`**: keep the 3 stacks in Vecs and follow the well known iterative rule:
- odd-numbered moves: move the smallest disk one step around a cycle (1->3->2->1 if n is odd,
  1->2->3->1 if n is even),
- even-numbered moves: make the only legal move that doesn't involve the smallest disk (compare the
  tops of the other two stacks).

The minimal solution is unique, so the tests check that all three produce exactly the same list of
moves for every n up to 16, and a checker plays the moves to make sure they're legal up to n = 20.

## Complexity

| algorithm   | time   | extra space |
|-------------|--------|-------------|
| `recursive` | O(2^n) | O(n) call stack depth |
| `bit_trick` | O(2^n) | O(1) |
| `simulate`  | O(2^n) | O(n) for the three stacks |

All of them have to output 2^n - 1 moves, so O(2^n) is the minimum. The output is 2 bytes per move
(65 535 moves = 128 KB for n = 16).

## Benchmark setup

Criterion, `benches/tower_of_hanoi.rs`, n through `black_box`. n = 4, 10, 16 (CSES max), and 20 (about a
million moves, 2 MB of output, bigger than CSES allows, to see if things change once the output doesn't fit
in L2). Every algorithm on every n.

Machine: Intel Xeon @ 2.30GHz cloud VM (2 cores), L1d 48 KiB, L2 2 MiB per core. Rust 1.97, release profile.

## Results

| n (moves) | recursive | bit_trick | simulate |
|---|---:|---:|---:|
| 4 (15) | 77 ns | 30.3 ns | 124 ns |
| 10 (1 023) | 3.99 µs | 2.78 µs | 3.92 µs |
| 16 (65 535) | 257 µs | 115 µs | 321 µs |
| 20 (1 048 575) | 3.99 ms | 1.53 ms | 4.32 ms |

Per move at n = 16: recursive ≈ 3.9 ns, bit_trick ≈ 1.8 ns, simulate ≈ 4.9 ns.

## Interpretation

**Same O(2^n), but bit_trick is ~2.3x faster than recursion and ~2.8x faster than simulation.**

- **bit_trick** does a few bit operations and two `% 3` per move (by a constant, so the compiler uses a
  multiply instead of a division), looks up the label in a 3-byte table, and pushes 2 bytes. No branches
  that depend on the data, no function calls, nothing read from memory except the tiny table.
- **recursive** makes a function call for every move (actually ~2 per move, counting the n == 0 calls):
  each call pushes a return address and arguments, sets up a stack frame and returns. The recursion depth is
  only n (≤ 20 frames), so the call stack stays in L1 and returns are predicted well. It's the *number* of
  calls that costs, not memory.
- **simulate** has to read the stacks to decide every even move: compare the two tops, pop from one Vec
  and push to another (with bounds and capacity checks). That's more instructions and a branch that depends on
  the data, which the predictor sometimes gets wrong. The stacks themselves hold at most n numbers, so they
  are always in L1.

**Cache behaviour:** the only real memory traffic is the output, written strictly in order. Going from
n = 16 (128 KB of output, fits in L2) to n = 20 (2 MB, the whole L2) the time per move stays the same or even
gets slightly better (bit_trick 1.76 -> 1.46 ns), because sequential writes are the best case for the cache:
full 64-byte lines are written and the hardware streams them out. So all three are limited by instructions,
not memory.

**Small n:** at n = 4 the fixed costs dominate (allocating the output Vec, simulate also allocates its 3
stacks), so simulate is the slowest there.

**Conclusion:** bit_trick is the fastest; `src/main.rs` uses `recursive` because it is the easiest to explain,
and printing the 65 535 lines takes way longer than computing them anyway.

## Bugs I hit along the way

1. **bit_trick ended on the wrong stack for even n.** The formula `from = (m & (m-1)) % 3`,
   `to = ((m | (m-1)) + 1) % 3` was used directly with stacks 0, 1, 2 -> 1, 2, 3. For odd n that's correct,
   but for even n the formula moves the tower to the *middle* stack. The CSES example (n = 2) caught it: the
   answer was 1 3 / 1 2 / 3 2 instead of 1 2 / 1 3 / 2 3. Fixed by swapping the labels of stacks 2 and 3 when
   n is even.
