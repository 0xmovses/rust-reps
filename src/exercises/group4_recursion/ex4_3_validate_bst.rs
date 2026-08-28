//! 4.3 — Validate Binary Search Tree
//!
//! Using the same TreeNode (see `common.rs`), determine if a tree is a
//! valid BST.
//!
//! Practice: passing Option<i64> bounds down through recursive calls — a
//! good test of comfort with Option composition (min/max/bounds-checking)
//! under pressure. (Use i64 bounds so i32::MIN/MAX values in the tree
//! don't cause overflow issues at the boundary.)

use super::common::TreeNode;

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    // TODO: recurse with (lower: Option<i64>, upper: Option<i64>) bounds.
    // At each node, check lower < val < upper (treating None as
    // unbounded), then recurse left with upper = Some(val) and right with
    // lower = Some(val).
    todo!()
}

// --- Variation ---------------------------------------------------------
// Given a valid BST and a target value, return the value in the tree
// closest to the target (BST property lets you do this in O(h) instead
// of a full traversal).

pub fn closest_bst_value(root: &Option<Box<TreeNode>>, target: f64) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_valid() {
        //     2
        //    / \
        //   1   3
        let tree = TreeNode::node(2, TreeNode::leaf(1), TreeNode::leaf(3));
        assert!(is_valid_bst(&tree));
    }

    #[test]
    fn example_invalid_root_violation() {
        //     5
        //    / \
        //   1   4
        //      / \
        //     3   6
        let tree = TreeNode::node(
            5,
            TreeNode::leaf(1),
            TreeNode::node(4, TreeNode::leaf(3), TreeNode::leaf(6)),
        );
        assert!(!is_valid_bst(&tree));
    }

    #[test]
    fn empty_tree_is_valid() {
        assert!(is_valid_bst(&None));
    }

    #[test]
    fn single_node_is_valid() {
        assert!(is_valid_bst(&TreeNode::leaf(1)));
    }

    #[test]
    fn deep_violation_not_caught_by_local_check_only() {
        // classic trap: a naive "compare with immediate parent only"
        // check passes this, but it's not a valid BST (10 is in the left
        // subtree of 5 but greater than it).
        let tree = TreeNode::node(
            5,
            TreeNode::node(3, TreeNode::leaf(1), TreeNode::leaf(10)),
            TreeNode::leaf(8),
        );
        assert!(!is_valid_bst(&tree));
    }

    #[test]
    fn duplicate_values_invalid() {
        // BST here is strict: equal values are not allowed.
        let tree = TreeNode::node(2, TreeNode::leaf(2), None);
        assert!(!is_valid_bst(&tree));
    }

    #[test]
    fn variant_closest_value_exact_match() {
        let tree = TreeNode::node(4, TreeNode::leaf(2), TreeNode::leaf(5));
        assert_eq!(closest_bst_value(&tree, 4.0), 4);
    }

    #[test]
    fn variant_closest_value_between_nodes() {
        //       4
        //      / \
        //     2   5
        //    / \
        //   1   3
        let tree = TreeNode::node(
            4,
            TreeNode::node(2, TreeNode::leaf(1), TreeNode::leaf(3)),
            TreeNode::leaf(5),
        );
        assert_eq!(closest_bst_value(&tree, 3.7), 4);
    }
}
