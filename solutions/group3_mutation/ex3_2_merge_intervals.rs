// 3.2 — Merge Intervals — reference solution
//
// Flow: sort by start so overlapping intervals become adjacent. Then
// build a new result Vec by walking the sorted list: for each interval,
// look at result's last pushed interval (`last_mut()`); if the current
// interval's start is <= that interval's end, they overlap — extend the
// last interval's end instead of pushing a new one. Otherwise push a new
// interval.

pub fn merge_intervals(mut intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    intervals.sort_by_key(|iv| iv.0);

    let mut result: Vec<(i32, i32)> = Vec::new();
    for (start, end) in intervals {
        if let Some(last) = result.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        result.push((start, end));
    }

    result
}

// Variation (Insert Interval): intervals is already sorted and
// non-overlapping, so a single O(n) pass suffices instead of a full sort:
//   1) copy every interval that ends strictly before new_interval starts
//   2) merge new_interval with every interval that overlaps it
//   3) copy the rest as-is
pub fn insert_interval(
    intervals: Vec<(i32, i32)>,
    new_interval: (i32, i32),
) -> Vec<(i32, i32)> {
    let mut result: Vec<(i32, i32)> = Vec::new();
    let mut iter = intervals.into_iter().peekable();
    let (mut new_start, mut new_end) = new_interval;

    while let Some(&(s, e)) = iter.peek() {
        if e < new_start {
            result.push((s, e));
            iter.next();
        } else {
            break;
        }
    }

    while let Some(&(s, e)) = iter.peek() {
        if s <= new_end {
            new_start = new_start.min(s);
            new_end = new_end.max(e);
            iter.next();
        } else {
            break;
        }
    }
    result.push((new_start, new_end));

    for iv in iter {
        result.push(iv);
    }

    result
}
