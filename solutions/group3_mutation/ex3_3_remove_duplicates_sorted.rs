// 3.3 — Remove Duplicates from Sorted Array (in-place) — reference solution
//
// Flow: because the array is sorted, all duplicates of a value are
// adjacent. `write` tracks the length of the deduplicated prefix built so
// far. Walk `read` forward; whenever nums[read] differs from the last
// element written (nums[write - 1]), copy it to nums[write] and advance
// write. write ends up equal to the new length.

pub fn remove_duplicates(nums: &mut Vec<i32>) -> usize {
    if nums.is_empty() {
        return 0;
    }

    let mut write = 1;
    for read in 1..nums.len() {
        if nums[read] != nums[write - 1] {
            nums[write] = nums[read];
            write += 1;
        }
    }

    write
}

// Variation: allow each value up to twice. Flow is the same read/write
// pattern, but the "keep this element?" check now looks two positions
// back (nums[write - 2]) instead of one: if the element two slots before
// `write` is different, we haven't hit the cap of two yet, so we can keep
// this occurrence.
pub fn remove_duplicates_allow_two(nums: &mut Vec<i32>) -> usize {
    if nums.len() <= 2 {
        return nums.len();
    }

    let mut write = 2;
    for read in 2..nums.len() {
        if nums[read] != nums[write - 2] {
            nums[write] = nums[read];
            write += 1;
        }
    }

    write
}
