//! 2.3 — Minimum Window Substring (stretch)
//!
//! Given strings s and t, find the minimum window in s that contains all
//! characters of t (with duplicates). Return "" if no such window exists.
//!
//! Harder sliding window with two HashMap<char, i32> counters. Good
//! stretch problem if 2.1/2.2 feel easy.

use std::collections::HashMap;

pub fn min_window(s: &str, t: &str) -> String {
    // TODO: build a `need: HashMap<char, i32>` count of t. Expand `right`
    // over s, tracking a `have: HashMap<char, i32>` window count and a
    // `satisfied` counter of how many distinct chars currently meet their
    // required count. Once fully satisfied, shrink `left` as far as
    // possible while still satisfied, recording the best window seen.
    todo!()
}

// --- Variation (Permutation in String) ----------------------------------
// Given s1 and s2, return true if s2 contains a permutation of s1 (i.e. a
// contiguous substring that is an anagram of s1).
//
// Practice: fixed-size window (length s1.len()) instead of a growing one —
// slide it across s2, comparing char-count maps as you go.

pub fn check_inclusion(s1: &str, s2: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert_eq!(min_window("ADOBECODEBANC", "ABC"), "BANC");
    }

    #[test]
    fn no_valid_window() {
        assert_eq!(min_window("a", "aa"), "");
    }

    #[test]
    fn single_char_match() {
        assert_eq!(min_window("a", "a"), "a");
    }

    #[test]
    fn t_longer_than_s() {
        assert_eq!(min_window("ab", "abc"), "");
    }

    #[test]
    fn whole_string_is_answer() {
        assert_eq!(min_window("abc", "cba"), "abc");
    }

    #[test]
    fn duplicate_chars_required() {
        // t needs two 'a's
        assert_eq!(min_window("aa", "aa"), "aa");
    }

    #[test]
    fn variant_permutation_present() {
        assert!(check_inclusion("ab", "eidbaooo"));
    }

    #[test]
    fn variant_permutation_absent() {
        assert!(!check_inclusion("ab", "eidboaoo"));
    }

    #[test]
    fn variant_s1_longer_than_s2() {
        assert!(!check_inclusion("abcd", "ab"));
    }

    #[test]
    fn variant_exact_match() {
        assert!(check_inclusion("abc", "bca"));
    }
}
