//! 1.2 — First Non-Repeating Character
//!
//! Given a string, return the index of the first character that does not
//! repeat. Return -1 (or None) if every character repeats.
//!
//! Target: O(n) time.
//! Forces you to combine a HashMap<char, usize> count pass with a second
//! ordered pass.

use std::collections::HashMap;

pub fn first_non_repeating_char(s: &str) -> Option<usize> {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    for (i, c) in s.chars().enumerate() {
        if counts[&c] == 1 {
            return Some(i);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        // "leetcode" -> 'l' at index 0 never repeats
        assert_eq!(first_non_repeating_char("leetcode"), Some(0));
    }

    #[test]
    fn first_repeats_second_does_not() {
        // "loveleetcode" -> 'v' at index 2 is first non-repeating
        assert_eq!(first_non_repeating_char("loveleetcode"), Some(2));
    }

    #[test]
    fn all_repeat() {
        assert_eq!(first_non_repeating_char("aabbcc"), None);
    }

    #[test]
    fn single_char() {
        assert_eq!(first_non_repeating_char("z"), Some(0));
    }

    #[test]
    fn empty_string() {
        assert_eq!(first_non_repeating_char(""), None);
    }

    #[test]
    fn non_repeating_at_end() {
        assert_eq!(first_non_repeating_char("aabbcz"), Some(4));
    }

    #[test]
    fn unicode_chars() {
        // multi-byte chars: index is by char position, not byte offset
        assert_eq!(first_non_repeating_char("aabbé"), Some(4));
    }
}
