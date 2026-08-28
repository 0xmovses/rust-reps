// 4.1 — Reverse a Linked List — reference solution
//
// Flow (iterative): keep two owned Option<Box<ListNode>> slots, `prev`
// and `curr`. `.take()` on curr.next is the key move — it replaces
// curr.next with None and hands you ownership of the rest of the list
// without needing to clone or fight the borrow checker. Each step:
// detach the remainder (`next = curr.next.take()`), point curr backward
// (`curr.next = prev`), shift prev/curr forward.

use super::common::ListNode;

pub fn reverse_list(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev: Option<Box<ListNode>> = None;

    while let Some(mut curr) = head.take() {
        head = curr.next.take();
        curr.next = prev;
        prev = Some(curr);
    }

    prev
}

// Variation (recursive): the naive "recurse to the tail, then fix up
// pointers on the way back" approach is awkward in Rust because once you
// move `node.next` into the recursive call, you no longer have a handle
// on it to reattach — you'd have to walk to the new tail every time
// (O(n^2)) or reach for unsafe/raw pointers.
//
// The clean idiomatic way is accumulator-style recursion: it's the same
// three-pointer shuffle as the iterative version, just expressed as a
// recursive call instead of a while loop. `prev` accumulates the
// reversed-so-far list; each call peels one node off `head`, points it
// backward at `prev`, and recurses on the rest.
pub fn reverse_list_recursive(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    fn go(
        mut head: Option<Box<ListNode>>,
        prev: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        match head.take() {
            None => prev,
            Some(mut node) => {
                let next = node.next.take();
                node.next = prev;
                go(next, Some(node))
            }
        }
    }

    go(head, None)
}
