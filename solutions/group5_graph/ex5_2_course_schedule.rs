// 5.2 — Course Schedule — reference solution
//
// Flow: build an adjacency list course -> [courses that depend on it]
// (i.e. edges point prereq -> dependent, so a DFS walks in "topological"
// direction). Cycle detection via DFS needs THREE states per node, not
// just visited/unvisited:
//   - unvisited: never touched
//   - in_progress: currently on the current DFS call stack
//   - done: fully explored, known safe
// If a DFS ever reaches a node that's `in_progress`, that's a back-edge
// -> cycle. Reaching a `done` node just means "already know this
// subgraph is fine, stop early" (memoization, not a cycle).

use std::collections::{HashMap, HashSet};

pub fn can_finish(num_courses: usize, prerequisites: &[(usize, usize)]) -> bool {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(course, prereq) in prerequisites {
        graph.entry(prereq).or_insert_with(Vec::new).push(course);
    }

    let mut in_progress: HashSet<usize> = HashSet::new();
    let mut done: HashSet<usize> = HashSet::new();

    fn dfs(
        node: usize,
        graph: &HashMap<usize, Vec<usize>>,
        in_progress: &mut HashSet<usize>,
        done: &mut HashSet<usize>,
    ) -> bool {
        if in_progress.contains(&node) {
            return false; // cycle
        }
        if done.contains(&node) {
            return true; // already verified safe
        }

        in_progress.insert(node);
        if let Some(neighbors) = graph.get(&node) {
            for &next in neighbors {
                if !dfs(next, graph, in_progress, done) {
                    return false;
                }
            }
        }
        in_progress.remove(&node);
        done.insert(node);
        true
    }

    for course in 0..num_courses {
        if !done.contains(&course) && !dfs(course, &graph, &mut in_progress, &mut done) {
            return false;
        }
    }

    true
}

// Variation (Course Schedule II): same cycle-detecting DFS, but on the
// way back up the call stack (after a node's neighbors are all done),
// push the node onto an order list. Because we only push a node once
// every dependency below it has already been pushed, reversing that list
// at the end gives a valid topological order.
pub fn find_order(num_courses: usize, prerequisites: &[(usize, usize)]) -> Vec<usize> {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(course, prereq) in prerequisites {
        graph.entry(prereq).or_insert_with(Vec::new).push(course);
    }

    let mut in_progress: HashSet<usize> = HashSet::new();
    let mut done: HashSet<usize> = HashSet::new();
    let mut order: Vec<usize> = Vec::new();

    fn dfs(
        node: usize,
        graph: &HashMap<usize, Vec<usize>>,
        in_progress: &mut HashSet<usize>,
        done: &mut HashSet<usize>,
        order: &mut Vec<usize>,
    ) -> bool {
        if in_progress.contains(&node) {
            return false;
        }
        if done.contains(&node) {
            return true;
        }

        in_progress.insert(node);
        if let Some(neighbors) = graph.get(&node) {
            for &next in neighbors {
                if !dfs(next, graph, in_progress, done, order) {
                    return false;
                }
            }
        }
        in_progress.remove(&node);
        done.insert(node);
        order.push(node); // dependencies-first order, reverse at the end
        true
    }

    for course in 0..num_courses {
        if !done.contains(&course)
            && !dfs(course, &graph, &mut in_progress, &mut done, &mut order)
        {
            return Vec::new();
        }
    }

    // `order` currently has each course's dependents pushed AFTER it
    // (since we push on the way back up, after neighbors are done), so
    // reverse to get prereqs-before-dependents.
    order.reverse();
    order
}
