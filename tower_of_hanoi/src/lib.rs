//! CSES 2165 - Tower of Hanoi
//! https://cses.fi/problemset/task/2165
//!
//! Move n disks from stack 1 to stack 3 (stack 2 is the helper), never putting
//! a bigger disk on a smaller one, in the minimum number of moves (2^n - 1).
//! Every function returns the list of moves as (from, to) with stacks 1..=3.

pub type Move = (u8, u8);

/// Approach 1: the textbook recursion.
/// To move n disks from A to C: move n-1 disks A -> B, move the biggest
/// disk A -> C, move the n-1 disks B -> C.
/// O(2^n) time (one call per move), O(n) recursion depth on the call stack.
pub fn recursive(n: u32) -> Vec<Move> {
    let mut moves = Vec::with_capacity((1usize << n) - 1);
    rec(n, 1, 3, 2, &mut moves);
    moves
}

fn rec(n: u32, from: u8, to: u8, via: u8, moves: &mut Vec<Move>) {
    if n == 0 {
        return;
    }
    rec(n - 1, from, via, to, moves);
    moves.push((from, to));
    rec(n - 1, via, to, from, moves);
}

/// Approach 2: compute move number m directly from its bits, no recursion
/// and no state. For move m (1-based), with stacks numbered 0, 1, 2:
///   from = (m & (m - 1)) % 3
///   to   = ((m | (m - 1)) + 1) % 3
/// This moves the tower to stack 2 when n is odd but to stack 1 when n is
/// even, so for even n we swap the names of stacks 1 and 2.
/// O(2^n) time, O(1) extra space.
pub fn bit_trick(n: u32) -> Vec<Move> {
    let total: u64 = (1u64 << n) - 1;
    let mut moves = Vec::with_capacity(total as usize);
    // label[k] = CSES stack number for formula stack k
    let label: [u8; 3] = if n % 2 == 1 { [1, 2, 3] } else { [1, 3, 2] };
    for m in 1..=total {
        let from = (m & (m - 1)) % 3;
        let to = ((m | (m - 1)) + 1) % 3;
        moves.push((label[from as usize], label[to as usize]));
    }
    moves
}

/// Approach 3: simulate the three stacks with the "smallest disk" rule.
/// Odd moves: move the smallest disk one step around a cycle
/// (1->3->2->1 for odd n, 1->2->3->1 for even n).
/// Even moves: there is exactly one legal move that doesn't touch the
/// smallest disk, do that one.
/// O(2^n) time, O(n) space for the stacks, but needs to look at the stacks
/// before every move.
pub fn simulate(n: u32) -> Vec<Move> {
    let total = (1usize << n) - 1;
    let mut moves = Vec::with_capacity(total);
    let mut stacks: [Vec<u32>; 3] = [(1..=n).rev().collect(), Vec::new(), Vec::new()];
    let dir: usize = if n % 2 == 1 { 2 } else { 1 }; // +2 == -1 (mod 3)
    let mut small = 0usize; // which stack the smallest disk is on
    for m in 1..=total {
        if m % 2 == 1 {
            let to = (small + dir) % 3;
            let d = stacks[small].pop().unwrap();
            stacks[to].push(d);
            moves.push((small as u8 + 1, to as u8 + 1));
            small = to;
        } else {
            // the two other stacks: move the smaller top onto the other one
            let a = (small + 1) % 3;
            let b = (small + 2) % 3;
            let top = |s: &Vec<u32>| s.last().copied().unwrap_or(u32::MAX);
            let (from, to) = if top(&stacks[a]) < top(&stacks[b]) { (a, b) } else { (b, a) };
            let d = stacks[from].pop().unwrap();
            stacks[to].push(d);
            moves.push((from as u8 + 1, to as u8 + 1));
        }
    }
    moves
}

/// Plays the moves on real stacks and checks they are legal and end with
/// every disk on stack 3. Used by the tests.
pub fn check(n: u32, moves: &[Move]) -> Result<(), String> {
    if moves.len() as u64 != (1u64 << n) - 1 {
        return Err(format!("{} moves, expected {}", moves.len(), (1u64 << n) - 1));
    }
    let mut stacks: [Vec<u32>; 3] = [(1..=n).rev().collect(), Vec::new(), Vec::new()];
    for (i, &(a, b)) in moves.iter().enumerate() {
        if !(1..=3).contains(&a) || !(1..=3).contains(&b) || a == b {
            return Err(format!("move {i}: bad stacks {a} {b}"));
        }
        let (a, b) = (a as usize - 1, b as usize - 1);
        let d = stacks[a].pop().ok_or(format!("move {i}: stack {} is empty", a + 1))?;
        if let Some(&top) = stacks[b].last() {
            if top < d {
                return Err(format!("move {i}: disk {d} on top of smaller disk {top}"));
            }
        }
        stacks[b].push(d);
    }
    if stacks[2].len() != n as usize {
        return Err("not all disks ended on stack 3".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cses_example() {
        let want = vec![(1, 2), (1, 3), (2, 3)];
        assert_eq!(recursive(2), want);
        assert_eq!(bit_trick(2), want);
        assert_eq!(simulate(2), want);
    }

    #[test]
    fn one_disk() {
        for m in [recursive(1), bit_trick(1), simulate(1)] {
            assert_eq!(m, vec![(1, 3)]);
        }
    }

    #[test]
    fn every_n_is_legal() {
        // up to the CSES max of 16, plus a few above it
        for n in 1..=20 {
            for (name, m) in [("recursive", recursive(n)), ("bit_trick", bit_trick(n)), ("simulate", simulate(n))] {
                if let Err(e) = check(n, &m) {
                    panic!("{name}, n={n}: {e}");
                }
            }
        }
    }

    #[test]
    fn all_produce_the_same_moves() {
        // the minimal solution is unique, so all three must agree exactly
        for n in 1..=16 {
            let r = recursive(n);
            assert_eq!(r, bit_trick(n), "n={n}");
            assert_eq!(r, simulate(n), "n={n}");
        }
    }
}
