//! 2.2 — Longest Substring Without Repeating Characters
//!
//! Given a string, find the length of the longest substring without
//! repeating characters.
//!
//! Target: O(n) sliding window using a HashMap<char, usize> to track
//! last-seen index. This is a very commonly reported Karat-style
//! question — know it cold.

use std::collections::HashMap;

pub fn length_of_longest_substring(s: &str) -> usize {
    // TODO: sliding window [left, right]. Track last-seen index of each
    // char in a HashMap<char, usize>. When you see a repeat inside the
    // current window, jump `left` to one past its last-seen index.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Return the actual longest substring (not just its length). On ties,
// return the first one encountered.

pub fn longest_substring_no_repeat(s: &str) -> String {
    todo!()
}

// --- Variation (Longest Substring With At Most K Distinct Characters) --
// Find the length of the longest substring that contains at most `k`
// distinct characters.
//
// Practice: same sliding window shape, but the shrink condition is
// "window has more than k distinct chars" (track counts in a
// HashMap<char, usize>, shrink while map.len() > k), not "char repeats".

pub fn length_of_longest_substring_k_distinct(s: &str, k: usize) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert_eq!(length_of_longest_substring("abcabcbb"), 3);
    }

    #[test]
    fn all_same_char() {
        assert_eq!(length_of_longest_substring("bbbbb"), 1);
    }

    #[test]
    fn mixed_repeat_pattern() {
        assert_eq!(length_of_longest_substring("pwwkew"), 3);
    }

    #[test]
    fn empty_string() {
        assert_eq!(length_of_longest_substring(""), 0);
    }

    #[test]
    fn no_repeats_at_all() {
        assert_eq!(length_of_longest_substring("abcdef"), 6);
    }

    #[test]
    fn repeat_jumps_left_past_stale_index() {
        // regression case for the "last-seen index might be before the
        // current window" bug
        assert_eq!(length_of_longest_substring("abba"), 2);
    }

    #[test]
    fn variant_returns_actual_substring() {
        assert_eq!(longest_substring_no_repeat("abcabcbb"), "abc");
    }

    #[test]
    fn variant_empty_string() {
        assert_eq!(longest_substring_no_repeat(""), "");
    }

    #[test]
    fn variant_k_distinct_basic() {
        assert_eq!(length_of_longest_substring_k_distinct("eceba", 2), 3); // "ece"
    }

    #[test]
    fn variant_k_distinct_zero() {
        assert_eq!(length_of_longest_substring_k_distinct("abc", 0), 0);
    }

    #[test]
    fn variant_k_distinct_larger_than_alphabet() {
        assert_eq!(length_of_longest_substring_k_distinct("aabbcc", 10), 6);
    }
}
