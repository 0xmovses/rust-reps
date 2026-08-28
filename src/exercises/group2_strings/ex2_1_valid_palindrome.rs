//! 2.1 — Valid Palindrome (alphanumeric only, case-insensitive)
//!
//! Given a string, determine if it's a palindrome considering only
//! alphanumeric characters, ignoring case.
//!
//! Practice: two-pointer over chars() collected into a Vec<char>, using
//! is_alphanumeric() and to_ascii_lowercase().

pub fn is_palindrome(s: &str) -> bool {
    // TODO: collect into Vec<char>, two-pointer from both ends, skipping
    // non-alphanumeric chars, comparing lowercased chars.
    todo!()
}

// --- Variation (Valid Palindrome II) ------------------------------------
// Same rules, but now you may delete at most one character before
// checking. Return true if the string can be made a valid palindrome by
// removing zero or one character (still alphanumeric-only, case-insensitive
// comparison of what remains, in original order).
//
// Practice: when the two pointers mismatch, try skipping either the left
// or the right character and recurse/check the remainder.

pub fn is_palindrome_with_one_removal(s: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn not_a_palindrome() {
        assert!(!is_palindrome("race a car"));
    }

    #[test]
    fn empty_after_filtering() {
        assert!(is_palindrome(" ,.;"));
    }

    #[test]
    fn single_char() {
        assert!(is_palindrome("a"));
    }

    #[test]
    fn mixed_alnum_not_palindrome() {
        assert!(!is_palindrome("0P"));
    }

    #[test]
    fn numeric_palindrome() {
        assert!(is_palindrome("12321"));
    }

    #[test]
    fn variant_no_removal_needed() {
        assert!(is_palindrome_with_one_removal("aba"));
    }

    #[test]
    fn variant_one_removal_fixes_it() {
        assert!(is_palindrome_with_one_removal("abca")); // remove 'b' or 'c'
    }

    #[test]
    fn variant_unfixable() {
        assert!(!is_palindrome_with_one_removal("abcdef"));
    }

    #[test]
    fn variant_case_and_punctuation() {
        assert!(is_palindrome_with_one_removal("A man, a plan, a canal: Panama"));
    }
}
