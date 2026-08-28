// 2.3 — Minimum Window Substring — reference solution
//
// Flow: build `need: HashMap<char, i32>` = counts required by t. Expand
// `right` over s, incrementing a `have: HashMap<char, i32>` window count.
// Track `satisfied`: how many distinct chars in `need` currently have
// have[c] >= need[c]. Whenever `satisfied == need.len()` (window covers
// t), try to shrink from `left` as far as possible while staying
// satisfied, recording the best (shortest) window at each fully-satisfied
// point before shrinking breaks it.

use std::collections::HashMap;

pub fn min_window(s: &str, t: &str) -> String {
    if t.is_empty() || s.len() < t.len() {
        return String::new();
    }

    let s_chars: Vec<char> = s.chars().collect();
    let mut need: HashMap<char, i32> = HashMap::new();
    for c in t.chars() {
        *need.entry(c).or_insert(0) += 1;
    }

    let mut have: HashMap<char, i32> = HashMap::new();
    let mut satisfied = 0;
    let required = need.len();

    let mut left = 0;
    let mut best_len = usize::MAX;
    let mut best_start = 0;

    for right in 0..s_chars.len() {
        let c = s_chars[right];
        if need.contains_key(&c) {
            let entry = have.entry(c).or_insert(0);
            *entry += 1;
            if *entry == need[&c] {
                satisfied += 1;
            }
        }

        while satisfied == required {
            if right - left + 1 < best_len {
                best_len = right - left + 1;
                best_start = left;
            }

            let lc = s_chars[left];
            if let Some(entry) = have.get_mut(&lc) {
                *entry -= 1;
                if *entry < need.get(&lc).copied().unwrap_or(0) {
                    satisfied -= 1;
                }
            }
            left += 1;
        }
    }

    if best_len == usize::MAX {
        String::new()
    } else {
        s_chars[best_start..best_start + best_len].iter().collect()
    }
}

// Variation (Permutation in String): fixed-size window of length
// s1.len(). Maintain a running char-count diff between the window and
// s1's required counts; slide one step at a time (add the entering char,
// remove the leaving char) instead of the growing/shrinking two-pointer
// above.
pub fn check_inclusion(s1: &str, s2: &str) -> bool {
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    if s1_chars.len() > s2_chars.len() {
        return false;
    }

    let mut need: HashMap<char, i32> = HashMap::new();
    for &c in &s1_chars {
        *need.entry(c).or_insert(0) += 1;
    }

    let mut window: HashMap<char, i32> = HashMap::new();
    let k = s1_chars.len();

    for i in 0..s2_chars.len() {
        *window.entry(s2_chars[i]).or_insert(0) += 1;

        if i >= k {
            let leaving = s2_chars[i - k];
            let entry = window.get_mut(&leaving).unwrap();
            *entry -= 1;
            if *entry == 0 {
                window.remove(&leaving);
            }
        }

        if i >= k - 1 && window == need {
            return true;
        }
    }

    false
}
