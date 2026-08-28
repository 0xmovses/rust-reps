// 2.1 — Valid Palindrome — reference solution
//
// Flow: collect chars once so you can index/two-pointer from both ends
// (str isn't directly indexable by char position). Move `left` and
// `right` toward each other, skipping any non-alphanumeric char on
// either side without moving the other pointer. When both point at
// alphanumeric chars, lowercase-compare them; mismatch => not a
// palindrome.

pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let (mut left, mut right) = (0isize, chars.len() as isize - 1);

    while left < right {
        if !chars[left as usize].is_alphanumeric() {
            left += 1;
            continue;
        }
        if !chars[right as usize].is_alphanumeric() {
            right -= 1;
            continue;
        }
        if chars[left as usize].to_ascii_lowercase() != chars[right as usize].to_ascii_lowercase()
        {
            return false;
        }
        left += 1;
        right -= 1;
    }

    true
}

// Variation (Valid Palindrome II): when the two pointers hit a mismatch,
// you get exactly one "skip" to spend — try skipping the left char or the
// right char and see if either remaining substring is a plain palindrome.
// Flow reuses a shared two-pointer palindrome-check helper over a
// sub-range of the filtered char vec.
pub fn is_palindrome_with_one_removal(s: &str) -> bool {
    let chars: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    fn is_pal_range(chars: &[char], mut left: usize, mut right: usize) -> bool {
        while left < right {
            if chars[left] != chars[right] {
                return false;
            }
            left += 1;
            right -= 1;
        }
        true
    }

    let (mut left, mut right) = (0isize, chars.len() as isize - 1);
    while left < right {
        let (l, r) = (left as usize, right as usize);
        if chars[l] != chars[r] {
            return is_pal_range(&chars, l + 1, r) || is_pal_range(&chars, l, r - 1);
        }
        left += 1;
        right -= 1;
    }

    true
}
