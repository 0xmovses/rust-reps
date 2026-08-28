//! 5.2 — Course Schedule (can-finish check)
//!
//! Given numCourses and a list of prerequisite pairs (course, prereq),
//! determine if it's possible to finish all courses (i.e. no cycle in
//! the dependency graph).
//!
//! Practice: build an adjacency list with HashMap<usize, Vec<usize>>,
//! then cycle-detect via DFS with a visited/in-progress state — genuinely
//! close to real dependency-graph problems you'd hit in protocol/runtime
//! work, so this one should feel natural once set up.

use std::collections::HashMap;

pub fn can_finish(num_courses: usize, prerequisites: &[(usize, usize)]) -> bool {
    // TODO: build adjacency list HashMap<usize, Vec<usize>> (course ->
    // its prereqs, or prereqs -> dependents, pick a direction and be
    // consistent). DFS each node with three states (unvisited / in
    // progress / done) tracked in e.g. two HashSet<usize> or a
    // Vec<u8> — if you ever re-enter an in-progress node, there's a cycle.
    todo!()
}

// --- Variation (Course Schedule II) --------------------------------------
// Same setup, but return a valid course order (topological sort) if one
// exists, or an empty Vec if it's impossible (there's a cycle). Any valid
// order is acceptable — tests below only check validity properties, not
// an exact sequence.

pub fn find_order(num_courses: usize, prerequisites: &[(usize, usize)]) -> Vec<usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn example_no_cycle() {
        assert!(can_finish(2, &[(1, 0)]));
    }

    #[test]
    fn example_cycle() {
        assert!(!can_finish(2, &[(1, 0), (0, 1)]));
    }

    #[test]
    fn no_prerequisites() {
        assert!(can_finish(3, &[]));
    }

    #[test]
    fn longer_chain_no_cycle() {
        assert!(can_finish(4, &[(1, 0), (2, 1), (3, 2)]));
    }

    #[test]
    fn self_dependency_is_a_cycle() {
        assert!(!can_finish(1, &[(0, 0)]));
    }

    #[test]
    fn diamond_dependency_no_cycle() {
        // 0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3 (as prereq pairs (course, prereq))
        assert!(can_finish(4, &[(1, 0), (2, 0), (3, 1), (3, 2)]));
    }

    #[test]
    fn longer_cycle() {
        assert!(!can_finish(3, &[(1, 0), (2, 1), (0, 2)]));
    }

    fn is_valid_order(order: &[usize], num_courses: usize, prereqs: &[(usize, usize)]) -> bool {
        if order.len() != num_courses {
            return false;
        }
        let seen: HashSet<usize> = order.iter().copied().collect();
        if seen.len() != num_courses {
            return false;
        }
        let position: HashMap<usize, usize> =
            order.iter().enumerate().map(|(i, &c)| (c, i)).collect();
        prereqs
            .iter()
            .all(|&(course, prereq)| position[&prereq] < position[&course])
    }

    #[test]
    fn variant_valid_order_returned() {
        let prereqs = [(1, 0), (2, 1), (3, 2)];
        let order = find_order(4, &prereqs);
        assert!(is_valid_order(&order, 4, &prereqs));
    }

    #[test]
    fn variant_cycle_returns_empty() {
        assert_eq!(find_order(2, &[(1, 0), (0, 1)]), Vec::<usize>::new());
    }

    #[test]
    fn variant_no_prereqs_any_order_valid() {
        let order = find_order(3, &[]);
        assert!(is_valid_order(&order, 3, &[]));
    }
}
