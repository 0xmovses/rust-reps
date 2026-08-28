//! 2.4 — Reverse Words in a String
//!
//! Given a string with words separated by spaces (possibly with extra
//! whitespace), reverse the order of the words. Collapse any extra
//! whitespace so the output has single spaces between words and no
//! leading/trailing spaces.
//!
//! Practice: split_whitespace(), rev(), collect::<Vec<&str>>().join(" ")
//! — but ALSO implement `reverse_words_manual` without those helpers,
//! since Karat sometimes restricts which stdlib conveniences feel "too
//! easy."

pub fn reverse_words(s: &str) -> String {
    // TODO: use split_whitespace() + rev() + collect + join(" ").
    todo!()
}

pub fn reverse_words_manual(s: &str) -> String {
    // TODO: same result, but without split_whitespace()/join(). Walk the
    // bytes/chars yourself, collecting words into a Vec<String> and
    // building the output manually (e.g. with push_str).
    todo!()
}

// --- Variation ---------------------------------------------------------
// Keep word order the same, but reverse the characters *within* each
// word (e.g. "Let's take LeetCode contest" ->
// "s'teL ekat edoCteeL tsetnoc"). Whitespace between words is preserved
// exactly as-is (this one does NOT collapse whitespace).

pub fn reverse_each_word(s: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert_eq!(reverse_words("the sky is blue"), "blue is sky the");
    }

    #[test]
    fn extra_whitespace_collapsed() {
        assert_eq!(reverse_words("  hello   world  "), "world hello");
    }

    #[test]
    fn single_word() {
        assert_eq!(reverse_words("hello"), "hello");
    }

    #[test]
    fn empty_string() {
        assert_eq!(reverse_words(""), "");
    }

    #[test]
    fn only_whitespace() {
        assert_eq!(reverse_words("   "), "");
    }

    #[test]
    fn manual_matches_stdlib_version() {
        let input = "  a good   example  ";
        assert_eq!(reverse_words_manual(input), reverse_words(input));
        assert_eq!(reverse_words_manual(input), "example good a");
    }

    #[test]
    fn manual_empty_string() {
        assert_eq!(reverse_words_manual(""), "");
    }

    #[test]
    fn variant_reverse_each_word() {
        assert_eq!(
            reverse_each_word("Let's take LeetCode contest"),
            "s'teL ekat edoCteeL tsetnoc"
        );
    }

    #[test]
    fn variant_preserves_whitespace() {
        assert_eq!(reverse_each_word("God Ding"), "doG gniD");
    }
}
