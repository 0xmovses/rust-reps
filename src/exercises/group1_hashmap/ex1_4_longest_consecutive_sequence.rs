//! 1.4 — Longest Consecutive Sequence
//!
//! Given an unsorted Vec<i32>, find the length of the longest run of
//! consecutive integers (e.g. [100, 4, 200, 1, 3, 2] -> 4, for 1,2,3,4).
//!
//! Target: O(n) time using a HashSet, not sorting.
//! Forces you to think about when to start counting from a number (only
//! if n - 1 isn't in the set).

use std::collections::HashSet;

pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
    // TODO: put everything in a HashSet<i32>. For each num, only start
    // counting a run if num - 1 is NOT in the set (i.e. num is a run start).
    // Then walk forward while num + 1, num + 2, ... are in the set.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Return the actual longest run as a Vec<i32> (e.g. [1, 2, 3, 4]) instead
// of just its length. On ties, return any one of the longest runs.

pub fn longest_consecutive_sequence(nums: Vec<i32>) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert_eq!(longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    }

    #[test]
    fn with_duplicates() {
        assert_eq!(longest_consecutive(vec![1, 2, 0, 1]), 3);
    }

    #[test]
    fn empty_input() {
        assert_eq!(longest_consecutive(vec![]), 0);
    }

    #[test]
    fn single_element() {
        assert_eq!(longest_consecutive(vec![7]), 1);
    }

    #[test]
    fn all_same_element() {
        assert_eq!(longest_consecutive(vec![5, 5, 5, 5]), 1);
    }

    #[test]
    fn negative_and_positive_run() {
        assert_eq!(longest_consecutive(vec![-1, -2, -3, 0, 1]), 5);
    }

    #[test]
    fn longer_example() {
        assert_eq!(longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
    }

    #[test]
    fn variant_returns_actual_run() {
        let mut result = longest_consecutive_sequence(vec![100, 4, 200, 1, 3, 2]);
        result.sort();
        assert_eq!(result, vec![1, 2, 3, 4]);
    }

    #[test]
    fn variant_empty_input() {
        assert_eq!(longest_consecutive_sequence(vec![]), Vec::<i32>::new());
    }
}
