//! 3.2 — Merge Intervals
//!
//! Given a Vec<(i32, i32)> of intervals, merge all overlapping intervals.
//!
//! Practice: sort first (sort_by_key), then build a new Vec by
//! pushing/mutating the last element — if let Some(last) = result.last_mut().

pub fn merge_intervals(mut intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    // TODO: sort by start (sort_by_key(|iv| iv.0)). Walk sorted intervals,
    // pushing into `result`; if the current interval overlaps
    // result.last_mut(), extend its end instead of pushing a new one.
    todo!()
}

// --- Variation (Insert Interval) ----------------------------------------
// `intervals` is already sorted and non-overlapping. Insert `new_interval`
// into it, merging as needed, and return the resulting sorted,
// non-overlapping list.
//
// Practice: same merging logic as above, but you don't get to just sort
// everything and forget about it — think about doing it in one O(n) pass:
// intervals strictly before, the merge region, intervals strictly after.

pub fn insert_interval(
    intervals: Vec<(i32, i32)>,
    new_interval: (i32, i32),
) -> Vec<(i32, i32)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        assert_eq!(
            merge_intervals(vec![(1, 3), (2, 6), (8, 10), (15, 18)]),
            vec![(1, 6), (8, 10), (15, 18)]
        );
    }

    #[test]
    fn touching_intervals_merge() {
        assert_eq!(merge_intervals(vec![(1, 4), (4, 5)]), vec![(1, 5)]);
    }

    #[test]
    fn unsorted_input() {
        assert_eq!(
            merge_intervals(vec![(5, 6), (1, 2), (3, 4)]),
            vec![(1, 2), (3, 4), (5, 6)]
        );
    }

    #[test]
    fn no_overlap() {
        assert_eq!(
            merge_intervals(vec![(1, 2), (3, 4)]),
            vec![(1, 2), (3, 4)]
        );
    }

    #[test]
    fn single_interval() {
        assert_eq!(merge_intervals(vec![(1, 5)]), vec![(1, 5)]);
    }

    #[test]
    fn empty_input() {
        assert_eq!(merge_intervals(vec![]), Vec::<(i32, i32)>::new());
    }

    #[test]
    fn fully_contained_interval() {
        assert_eq!(
            merge_intervals(vec![(1, 10), (2, 3), (4, 5)]),
            vec![(1, 10)]
        );
    }

    #[test]
    fn variant_insert_no_overlap() {
        assert_eq!(
            insert_interval(vec![(1, 3), (6, 9)], (2, 5)),
            vec![(1, 5), (6, 9)]
        );
    }

    #[test]
    fn variant_insert_merges_several() {
        assert_eq!(
            insert_interval(
                vec![(1, 2), (3, 5), (6, 7), (8, 10), (12, 16)],
                (4, 8)
            ),
            vec![(1, 2), (3, 10), (12, 16)]
        );
    }

    #[test]
    fn variant_insert_into_empty() {
        assert_eq!(insert_interval(vec![], (5, 7)), vec![(5, 7)]);
    }

    #[test]
    fn variant_insert_before_all() {
        assert_eq!(
            insert_interval(vec![(3, 5)], (0, 1)),
            vec![(0, 1), (3, 5)]
        );
    }
}
