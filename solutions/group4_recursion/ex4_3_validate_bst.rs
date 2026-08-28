// 4.3 — Validate Binary Search Tree — reference solution
//
// Flow: a node's value isn't just bounded by its immediate parent — it's
// bounded by EVERY ancestor on the path from the root (a left descendant
// must be less than all its ancestors, not just its direct parent).
// So thread (lower, upper) bounds down through the recursion: at each
// node, check lower < val < upper, then recurse left with a tightened
// upper bound (= this node's val) and right with a tightened lower bound.
// Option<i64> represents "no bound yet" as None; i64 avoids overflow
// issues if node values sit at i32::MIN/MAX.

use super::common::TreeNode;

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    fn valid(node: &Option<Box<TreeNode>>, lower: Option<i64>, upper: Option<i64>) -> bool {
        match node {
            None => true,
            Some(n) => {
                let val = n.val as i64;
                if let Some(lo) = lower {
                    if val <= lo {
                        return false;
                    }
                }
                if let Some(hi) = upper {
                    if val >= hi {
                        return false;
                    }
                }
                valid(&n.left, lower, Some(val)) && valid(&n.right, Some(val), upper)
            }
        }
    }

    valid(root, None, None)
}

// Variation: closest value to target. BST property means at each node
// you can discard one whole subtree: if target < node.val, the answer
// can't be in the right subtree (everything there is even bigger), so
// only recurse left, and vice versa. That gives O(h) instead of a full
// traversal.
pub fn closest_bst_value(root: &Option<Box<TreeNode>>, target: f64) -> i32 {
    let mut best = root.as_ref().expect("non-empty tree").val;
    let mut node = root;

    while let Some(n) = node {
        if ((n.val as f64) - target).abs() < ((best as f64) - target).abs() {
            best = n.val;
        }
        node = if target < n.val as f64 {
            &n.left
        } else {
            &n.right
        };
    }

    best
}
