// 1.4 — Longest Consecutive Sequence — reference solution
//
// Flow: put every number in a HashSet for O(1) membership checks. The
// key trick for O(n) overall (instead of O(n^2)): only START counting a
// run from numbers that are a run's start, i.e. num - 1 is NOT in the
// set. That guarantees each number is only ever the "start" of one
// counting walk across the whole algorithm, so total work across all
// walks is O(n) even though it looks like a nested loop.

use std::collections::HashSet;

pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
    let set: HashSet<i32> = nums.into_iter().collect();
    let mut best = 0;

    for &n in &set {
        if set.contains(&(n - 1)) {
            continue; // not a run start, some earlier number will count it
        }
        let mut len = 1;
        let mut cur = n;
        while set.contains(&(cur + 1)) {
            cur += 1;
            len += 1;
        }
        best = best.max(len);
    }

    best
}

// Variation: return the actual run, not just its length. Same shape, but
// remember the run's start whenever we beat the current best.
pub fn longest_consecutive_sequence(nums: Vec<i32>) -> Vec<i32> {
    let set: HashSet<i32> = nums.into_iter().collect();
    let mut best_start = 0;
    let mut best_len = 0;

    for &n in &set {
        if set.contains(&(n - 1)) {
            continue;
        }
        let mut len = 1;
        let mut cur = n;
        while set.contains(&(cur + 1)) {
            cur += 1;
            len += 1;
        }
        if len > best_len {
            best_len = len;
            best_start = n;
        }
    }

    (best_start..best_start + best_len).collect()
}
