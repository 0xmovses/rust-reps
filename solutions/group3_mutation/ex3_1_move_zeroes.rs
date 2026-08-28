// 3.1 — Move Zeroes — reference solution
//
// Flow: `write` marks the boundary of "non-zero elements placed so far".
// Walk `read` across the whole vec; every time you find a non-zero,
// swap it into position `write` and advance `write`. Everything from
// `write` onward after the pass is zero, in relative order, because the
// swap either moves a zero rightward (fine, order among zeros doesn't
// matter) or is a no-op (write == read).

pub fn move_zeroes(nums: &mut Vec<i32>) {
    let mut write = 0;
    for read in 0..nums.len() {
        if nums[read] != 0 {
            nums.swap(write, read);
            write += 1;
        }
    }
}

// Variation: generalize to an arbitrary target value, and count swaps.
pub fn move_value_to_end(nums: &mut Vec<i32>, value: i32) -> usize {
    let mut write = 0;
    let mut swaps = 0;
    for read in 0..nums.len() {
        if nums[read] != value {
            if write != read {
                nums.swap(write, read);
                swaps += 1;
            }
            write += 1;
        }
    }
    swaps
}
