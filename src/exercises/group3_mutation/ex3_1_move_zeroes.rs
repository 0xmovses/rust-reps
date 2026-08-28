//! 3.1 — Move Zeroes
//!
//! Given a Vec<i32>, move all zeroes to the end while maintaining the
//! relative order of non-zero elements, in-place.
//!
//! Practice: two-pointer in-place swap — the classic case where trying
//! to .remove() while iterating will fight you.

pub fn move_zeroes(nums: &mut Vec<i32>) {
    // TODO: two-pointer. `write` tracks where the next non-zero element
    // should go; walk `read` across the whole vec, swapping non-zero
    // elements into `write` and advancing it.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Same idea, but generalized: move all instances of `value` to the end,
// in-place, preserving relative order of the rest. Return the number of
// swaps performed.

pub fn move_value_to_end(nums: &mut Vec<i32>, value: i32) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        let mut nums = vec![0, 1, 0, 3, 12];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![1, 3, 12, 0, 0]);
    }

    #[test]
    fn no_zeroes() {
        let mut nums = vec![1, 2, 3];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![1, 2, 3]);
    }

    #[test]
    fn all_zeroes() {
        let mut nums = vec![0, 0, 0];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![0, 0, 0]);
    }

    #[test]
    fn empty_vec() {
        let mut nums: Vec<i32> = vec![];
        move_zeroes(&mut nums);
        assert_eq!(nums, Vec::<i32>::new());
    }

    #[test]
    fn single_zero_at_front() {
        let mut nums = vec![0, 1];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![1, 0]);
    }

    #[test]
    fn negative_numbers_preserved() {
        let mut nums = vec![0, -1, 0, -2];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![-1, -2, 0, 0]);
    }

    #[test]
    fn variant_move_arbitrary_value() {
        let mut nums = vec![2, 1, 2, 3, 2];
        let swaps = move_value_to_end(&mut nums, 2);
        assert_eq!(nums, vec![1, 3, 2, 2, 2]);
        assert!(swaps >= 1);
    }

    #[test]
    fn variant_value_not_present() {
        let mut nums = vec![1, 2, 3];
        let swaps = move_value_to_end(&mut nums, 9);
        assert_eq!(nums, vec![1, 2, 3]);
        assert_eq!(swaps, 0);
    }
}
