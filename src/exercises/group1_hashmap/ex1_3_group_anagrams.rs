//! 1.3 — Group Anagrams
//!
//! Given a Vec<String>, group the strings that are anagrams of each other.
//! Return groups in any order.
//!
//! Target: O(n * k log k) where k is max string length.
//! Forces you to build a canonical key (sorted chars) and use
//! entry().or_insert_with(Vec::new).

use std::collections::HashMap;

pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    // TODO: for each string, build a canonical key (e.g. sorted chars),
    // group by that key in a HashMap<String, Vec<String>>, then collect
    // the values.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Same grouping, but return only the size of the largest anagram group.
// Practice: reuse the same canonical-key approach without building the
// full grouped output.

pub fn largest_anagram_group_size(strs: Vec<String>) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn normalize(groups: Vec<Vec<String>>) -> HashSet<Vec<String>> {
        groups
            .into_iter()
            .map(|mut g| {
                g.sort();
                g
            })
            .collect()
    }

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn example_basic() {
        let input = strs(&["eat", "tea", "tan", "ate", "nat", "bat"]);
        let expected: HashSet<Vec<String>> = [
            strs(&["ate", "eat", "tea"]),
            strs(&["nat", "tan"]),
            strs(&["bat"]),
        ]
        .into_iter()
        .collect();

        assert_eq!(normalize(group_anagrams(input)), expected);
    }

    #[test]
    fn empty_string_input() {
        let input = strs(&[""]);
        let expected: HashSet<Vec<String>> = [strs(&[""])].into_iter().collect();
        assert_eq!(normalize(group_anagrams(input)), expected);
    }

    #[test]
    fn single_char_groups() {
        let input = strs(&["a"]);
        let expected: HashSet<Vec<String>> = [strs(&["a"])].into_iter().collect();
        assert_eq!(normalize(group_anagrams(input)), expected);
    }

    #[test]
    fn no_anagrams_all_separate() {
        let input = strs(&["abc", "def", "ghi"]);
        let expected: HashSet<Vec<String>> = [strs(&["abc"]), strs(&["def"]), strs(&["ghi"])]
            .into_iter()
            .collect();
        assert_eq!(normalize(group_anagrams(input)), expected);
    }

    #[test]
    fn empty_input() {
        let input: Vec<String> = vec![];
        assert_eq!(group_anagrams(input), Vec::<Vec<String>>::new());
    }

    #[test]
    fn largest_group_basic() {
        let input = strs(&["eat", "tea", "tan", "ate", "nat", "bat"]);
        assert_eq!(largest_anagram_group_size(input), 3);
    }

    #[test]
    fn largest_group_all_unique() {
        let input = strs(&["abc", "def"]);
        assert_eq!(largest_anagram_group_size(input), 1);
    }

    #[test]
    fn largest_group_empty() {
        let input: Vec<String> = vec![];
        assert_eq!(largest_anagram_group_size(input), 0);
    }
}
