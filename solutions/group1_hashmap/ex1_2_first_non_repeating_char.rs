// 1.2 — First Non-Repeating Character — reference solution
//
// Flow: you can't know a char is "non-repeating" until you've seen the
// WHOLE string, so this is inherently two passes:
//   1) count every char's total occurrences into a HashMap<char, usize>
//   2) walk the string again IN ORDER and return the index of the first
//      char whose count is 1.
// The second pass must be in original order, which is why you re-iterate
// `s` rather than iterating the HashMap (HashMaps have no stable order).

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
