// 2.2 — Longest Substring Without Repeating Characters — reference solution
//
// Flow: classic sliding window. `left`/`right` define the current
// no-repeat window. Walk `right` forward one char at a time. If the char
// was seen before AND its last-seen index is >= left (i.e. it's still
// inside the current window, not some stale earlier occurrence), jump
// `left` to one past that last-seen index. Always update last-seen index
// and track the best window length seen so far.

use std::collections::HashMap;

pub fn length_of_longest_substring(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut left = 0;
    let mut best = 0;

    for (right, &c) in chars.iter().enumerate() {
        if let Some(&idx) = last_seen.get(&c) {
            if idx >= left {
                left = idx + 1;
            }
        }
        last_seen.insert(c, right);
        best = best.max(right - left + 1);
    }

    best
}

// Variation: return the substring itself — same window walk, just record
// (left, right) bounds whenever a new best is found instead of only the
// length.
pub fn longest_substring_no_repeat(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut left = 0;
    let mut best_start = 0;
    let mut best_len = 0;

    for (right, &c) in chars.iter().enumerate() {
        if let Some(&idx) = last_seen.get(&c) {
            if idx >= left {
                left = idx + 1;
            }
        }
        last_seen.insert(c, right);
        if right - left + 1 > best_len {
            best_len = right - left + 1;
            best_start = left;
        }
    }

    chars[best_start..best_start + best_len].iter().collect()
}

// Variation (at most k distinct chars): same window shape, but the
// shrink condition changes from "char repeats in window" to "window has
// more than k distinct chars". Track per-char counts in the window; while
// counts.len() > k, decrement/remove the char at `left` and advance left.
pub fn length_of_longest_substring_k_distinct(s: &str, k: usize) -> usize {
    if k == 0 {
        return 0;
    }
    let chars: Vec<char> = s.chars().collect();
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut left = 0;
    let mut best = 0;

    for right in 0..chars.len() {
        *counts.entry(chars[right]).or_insert(0) += 1;

        while counts.len() > k {
            let c = chars[left];
            let count = counts.get_mut(&c).unwrap();
            *count -= 1;
            if *count == 0 {
                counts.remove(&c);
            }
            left += 1;
        }

        best = best.max(right - left + 1);
    }

    best
}
