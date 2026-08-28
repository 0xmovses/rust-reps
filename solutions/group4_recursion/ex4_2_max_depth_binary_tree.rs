// 4.2 — Maximum Depth of Binary Tree — reference solution
//
// Flow: `.as_ref()` on the Option<Box<TreeNode>> borrows it instead of
// consuming it, which is what lets you recurse into left AND right
// without moving the tree out from under you. Base case: an empty
// subtree contributes depth 0. Otherwise: 1 (for this node) plus
// whichever child subtree is deeper.

use super::common::TreeNode;

pub fn max_depth(root: &Option<Box<TreeNode>>) -> i32 {
    match root {
        None => 0,
        Some(node) => 1 + max_depth(&node.left).max(max_depth(&node.right)),
    }
}

// Variation: minimum depth to the nearest leaf. The trap: if a node has
// only one child, you must follow the non-null side — you can't treat a
// one-child node as a leaf with depth 1, because "leaf" means no
// children at all.
pub fn min_depth(root: &Option<Box<TreeNode>>) -> i32 {
    match root {
        None => 0,
        Some(node) => match (&node.left, &node.right) {
            (None, None) => 1,
            (None, Some(_)) => 1 + min_depth(&node.right),
            (Some(_), None) => 1 + min_depth(&node.left),
            (Some(_), Some(_)) => 1 + min_depth(&node.left).min(min_depth(&node.right)),
        },
    }
}
