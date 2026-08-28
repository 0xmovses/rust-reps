//! 1.1 — Two Sum
//!
//! Given a vector of integers `nums` and a target `i32`, return the indices
//! of the two numbers that add up to `target`. Assume exactly one solution
//! exists, and you can't use the same element twice.
//!
//! Target: O(n) time, O(n) space.

use std::collections::HashMap;

pub fn two_sum(nums: &[i32], target: i32) -> Vec<usize> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (i, &n) in nums.iter().enumerate() {
        let complement = target - n;
        if let Some(&j) = seen.get(&complement) {
            return vec![j, i];
        }
        seen.insert(n, i);
    }
    panic!("no two sum solution found")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pair(nums: &[i32], target: i32, expected: Vec<usize>) {
        let result = two_sum(nums, target);
        assert_eq!(result.len(), 2);
        assert_eq!(result, expected);

        // sanity: the returned indices actually sum to target
        assert_eq!(nums[result[0]] + nums[result[1]], target);
    }

    #[test]
    fn example_basic() {
        assert_pair(&[2, 7, 11, 15], 9, vec![0, 1]);
    }

    #[test]
    fn solution_not_at_start() {
        assert_pair(&[3, 2, 4], 6, vec![1, 2]);
    }

    #[test]
    fn duplicate_values() {
        assert_pair(&[3, 3], 6, vec![0, 1]);
    }

    #[test]
    fn negative_numbers() {
        assert_pair(&[-1, -2, -3, -4, -5], -8, vec![2, 4]);
    }

    #[test]
    fn zero_target() {
        assert_pair(&[0, 4, 3, 0], 0, vec![0, 3]);
    }

    #[test]
    fn solution_at_end() {
        assert_pair(&[1, 2, 3, 4, 5, 9], 14, vec![4, 5]);
    }

    #[test]
    #[should_panic(expected = "no two sum solution found")]
    fn no_solution_panics() {
        two_sum(&[1, 2, 3], 100);
    }
}
