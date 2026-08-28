//! 3.3 — Remove Duplicates from Sorted Array (in-place)
//!
//! Given a sorted Vec<i32>, remove duplicates in-place so each element
//! appears once, and return the new length. Elements beyond the returned
//! length don't matter.
//!
//! Practice: read/write pointer pattern — a classic "mutate while
//! iterating" trap if done naively.

pub fn remove_duplicates(nums: &mut Vec<i32>) -> usize {
    // TODO: read/write two-pointer. `write` tracks the end of the
    // deduplicated prefix; walk `read` forward, and whenever
    // nums[read] != nums[write - 1], copy it into nums[write] and advance.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Same setup, but each value may appear at most twice (not just once).
// E.g. [1,1,1,2,2,3] -> length 5, array becomes [1,1,2,2,3,_].

pub fn remove_duplicates_allow_two(nums: &mut Vec<i32>) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        let mut nums = vec![1, 1, 2];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 2);
        assert_eq!(&nums[..len], &[1, 2]);
    }

    #[test]
    fn longer_example() {
        let mut nums = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 5);
        assert_eq!(&nums[..len], &[0, 1, 2, 3, 4]);
    }

    #[test]
    fn no_duplicates() {
        let mut nums = vec![1, 2, 3];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 3);
        assert_eq!(&nums[..len], &[1, 2, 3]);
    }

    #[test]
    fn all_same() {
        let mut nums = vec![5, 5, 5, 5];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 1);
        assert_eq!(&nums[..len], &[5]);
    }

    #[test]
    fn empty_vec() {
        let mut nums: Vec<i32> = vec![];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 0);
    }

    #[test]
    fn single_element() {
        let mut nums = vec![7];
        let len = remove_duplicates(&mut nums);
        assert_eq!(len, 1);
        assert_eq!(&nums[..len], &[7]);
    }

    #[test]
    fn variant_allow_two_basic() {
        let mut nums = vec![1, 1, 1, 2, 2, 3];
        let len = remove_duplicates_allow_two(&mut nums);
        assert_eq!(len, 5);
        assert_eq!(&nums[..len], &[1, 1, 2, 2, 3]);
    }

    #[test]
    fn variant_allow_two_no_triples() {
        let mut nums = vec![1, 2, 3];
        let len = remove_duplicates_allow_two(&mut nums);
        assert_eq!(len, 3);
        assert_eq!(&nums[..len], &[1, 2, 3]);
    }

    #[test]
    fn variant_allow_two_all_same() {
        let mut nums = vec![1, 1, 1, 1];
        let len = remove_duplicates_allow_two(&mut nums);
        assert_eq!(len, 2);
        assert_eq!(&nums[..len], &[1, 1]);
    }
}
