// 1.3 — Group Anagrams — reference solution
//
// Flow: two anagrams share the same multiset of characters, so sorting a
// string's chars gives a canonical "key" that's identical for every
// anagram in a group. Walk the input once, compute each string's key,
// and bucket it into a HashMap<key, Vec<original_string>> using
// entry().or_insert_with(Vec::new).push(...). At the end, drain the map's
// values.

use std::collections::HashMap;

pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();

    for s in strs {
        let mut chars: Vec<char> = s.chars().collect();
        chars.sort_unstable();
        let key: String = chars.into_iter().collect();
        groups.entry(key).or_insert_with(Vec::new).push(s);
    }

    groups.into_values().collect()
}

// Variation: largest group size — same bucketing, just track a running max
// of bucket length instead of returning the buckets themselves.
pub fn largest_anagram_group_size(strs: Vec<String>) -> usize {
    let mut groups: HashMap<String, usize> = HashMap::new();

    for s in &strs {
        let mut chars: Vec<char> = s.chars().collect();
        chars.sort_unstable();
        let key: String = chars.into_iter().collect();
        *groups.entry(key).or_insert(0) += 1;
    }

    groups.into_values().max().unwrap_or(0)
}
