//! 4.2 — Maximum Depth of Binary Tree
//!
//! Define struct TreeNode { val, left: Option<Box<TreeNode>>, right: ... }
//! (see `common.rs`) and find its max depth, recursively.
//!
//! Practice: pattern-matching Option<Box<T>> with as_ref() / as_deref() to
//! recurse without consuming the tree.

use super::common::TreeNode;

pub fn max_depth(root: &Option<Box<TreeNode>>) -> i32 {
    // TODO: recurse using root.as_ref() / as_deref(). Base case: None -> 0.
    // Otherwise: 1 + max(max_depth(&node.left), max_depth(&node.right)).
    todo!()
}

// --- Variation ---------------------------------------------------------
// Find the minimum depth: the number of nodes along the shortest path
// from the root down to the nearest leaf. Note: a node with only one
// child does NOT count as a leaf for this purpose — you must follow the
// non-null side.

pub fn min_depth(root: &Option<Box<TreeNode>>) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        //       3
        //      / \
        //     9  20
        //        / \
        //       15  7
        let tree = TreeNode::node(
            3,
            TreeNode::leaf(9),
            TreeNode::node(20, TreeNode::leaf(15), TreeNode::leaf(7)),
        );
        assert_eq!(max_depth(&tree), 3);
    }

    #[test]
    fn empty_tree() {
        assert_eq!(max_depth(&None), 0);
    }

    #[test]
    fn single_node() {
        assert_eq!(max_depth(&TreeNode::leaf(1)), 1);
    }

    #[test]
    fn left_skewed() {
        let tree = TreeNode::node(
            1,
            TreeNode::node(2, TreeNode::leaf(3), None),
            None,
        );
        assert_eq!(max_depth(&tree), 3);
    }

    #[test]
    fn variant_min_depth_basic() {
        let tree = TreeNode::node(
            3,
            TreeNode::leaf(9),
            TreeNode::node(20, TreeNode::leaf(15), TreeNode::leaf(7)),
        );
        assert_eq!(min_depth(&tree), 2);
    }

    #[test]
    fn variant_min_depth_one_sided_child() {
        // root only has a right child, so min depth must follow it, not
        // treat root as a leaf.
        let tree = TreeNode::node(1, None, TreeNode::leaf(2));
        assert_eq!(min_depth(&tree), 2);
    }

    #[test]
    fn variant_min_depth_empty() {
        assert_eq!(min_depth(&None), 0);
    }
}
