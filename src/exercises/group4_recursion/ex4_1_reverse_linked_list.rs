//! 4.1 — Reverse a Linked List
//!
//! Define a simple struct ListNode { val: i32, next: Option<Box<ListNode>> }
//! (see `common.rs`) and reverse it, iteratively.
//!
//! Practice: .take() on Option to move ownership without fighting the
//! borrow checker — this single method resolves 90% of linked-list
//! ownership pain.

use super::common::ListNode;

pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    // TODO: iterative reversal. Keep `prev: Option<Box<ListNode>>` and
    // `curr: Option<Box<ListNode>>`. Loop: `next = curr.next.take()`,
    // `curr.next = prev`, `prev = Some(curr)`, `curr = next`.
    todo!()
}

// --- Variation ---------------------------------------------------------
// Same result, but recursive instead of iterative.
//
// Practice: recursion on Option<Box<T>> — the base case is None or a
// single node; otherwise recurse on `head.next.take()` first, then fix up
// the pointer at the bottom of the call stack.

pub fn reverse_list_recursive(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_basic() {
        let head = ListNode::from_vec(&[1, 2, 3, 4, 5]);
        let reversed = reverse_list(head);
        assert_eq!(ListNode::to_vec(&reversed), vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn empty_list() {
        let head = ListNode::from_vec(&[]);
        let reversed = reverse_list(head);
        assert_eq!(ListNode::to_vec(&reversed), Vec::<i32>::new());
    }

    #[test]
    fn single_node() {
        let head = ListNode::from_vec(&[42]);
        let reversed = reverse_list(head);
        assert_eq!(ListNode::to_vec(&reversed), vec![42]);
    }

    #[test]
    fn two_nodes() {
        let head = ListNode::from_vec(&[1, 2]);
        let reversed = reverse_list(head);
        assert_eq!(ListNode::to_vec(&reversed), vec![2, 1]);
    }

    #[test]
    fn variant_recursive_matches_iterative() {
        let head = ListNode::from_vec(&[1, 2, 3, 4, 5]);
        let reversed = reverse_list_recursive(head);
        assert_eq!(ListNode::to_vec(&reversed), vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn variant_recursive_empty_list() {
        let head = ListNode::from_vec(&[]);
        let reversed = reverse_list_recursive(head);
        assert_eq!(ListNode::to_vec(&reversed), Vec::<i32>::new());
    }
}
