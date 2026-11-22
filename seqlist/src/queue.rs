//! A singly linked queue built on raw pointers, with O(1) push and pop at the
//! front and a tail pointer for O(1) access to the back.
//!
//! All `unsafe` code in the crate lives in this module. Each block is
//! justified against the invariants documented on [`Queue`].

#![warn(clippy::undocumented_unsafe_blocks)]

use crate::sequence::{BackSequence, Sequence};
use std::{
    fmt,
    ptr::{self, null_mut},
};

struct Node<T> {
    item: T,
    next: *mut Node<T>,
}

/// A singly linked queue with O(1) push, pop and length at the front, and a
/// tail pointer to the last node. Removing from the back takes O(n) time.
///
/// Invariants (every method must preserve these):
/// - `head` and `tail` are both null (empty queue) or both non-null.
/// - Every non-null pointer reachable from `head` was created by
///   `Box::into_raw` and points to a live node owned by this queue.
/// - Each node is reachable exactly once, so each is freed exactly once.
/// - `tail` points to the last node, whose `next` is null.
/// - `len` equals the number of nodes.
pub struct Queue<T> {
    len: usize,
    head: *mut Node<T>,
    tail: *mut Node<T>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Queue<T> {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self {
            len: 0,
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
        }
    }
}

impl<T> Sequence for Queue<T> {
    type Item = T;

    fn push_front(&mut self, item: Self::Item) {
        let node = Box::into_raw(Box::new(Node {
            item,
            next: self.head,
        }));
        if self.tail.is_null() {
            // The queue was empty, so the new node is also the last node.
            self.tail = node;
        }
        self.head = node;
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<Self::Item> {
        if self.head.is_null() {
            return None;
        }
        // SAFETY: `head` is non-null (checked above), so by the invariants it
        // points to a live node created by `Box::into_raw`. We take ownership
        // of it exactly once and unlink it below, so it can never be freed or
        // reached again.
        let node = unsafe { Box::from_raw(self.head) };
        self.head = node.next;
        if self.head.is_null() {
            // We removed the last node, so `tail` must not point at it.
            self.tail = ptr::null_mut();
        }
        self.len -= 1;
        Some(node.item)
    }

    fn peek_front(&self) -> Option<&Self::Item> {
        // SAFETY: `head` is null or points to a live node. The returned
        // reference is tied to `&self`, so no `&mut self` method can free or
        // relink the node while the reference exists.
        unsafe { self.head.as_ref() }.map(|node| &node.item)
    }

    fn peek_front_mut(&mut self) -> Option<&mut Self::Item> {
        // SAFETY: `head` is null or points to a live node. The returned
        // reference is tied to `&mut self`, so it is the only access to the
        // node for as long as it exists.
        unsafe { self.head.as_mut() }.map(|node| &mut node.item)
    }

    fn len(&self) -> usize {
        self.len
    }

    fn reverse(&mut self) {
        // The current head becomes the last node (null if the queue is empty).
        self.tail = self.head;
        let mut prev: *mut Node<T> = ptr::null_mut();
        let mut current = self.head;
        while !current.is_null() {
            // SAFETY: `current` is non-null and was reached by following
            // `next` from `head`, so it points to a live node. We hold
            // `&mut self`, so nothing else can access the nodes meanwhile.
            unsafe {
                let next = (*current).next;
                (*current).next = prev;
                prev = current;
                current = next;
            }
        }
        self.head = prev;
    }
}

impl<T> BackSequence for Queue<T> {
    fn push_back(&mut self, item: Self::Item) {
        let node = Box::into_raw(Box::new(Node {
            item,
            next: null_mut(),
        }));
        if self.head.is_null() {
            // The queue was empty, so the new node is also the last node.
            self.head = node;
        } else {
            // SAFETY: `head` is non-null, so by the invariant `tail` is too, and it points
            // to the live last node. We hold `&mut self`, so nothing else is accessing it.
            unsafe {
                (*self.tail).next = node;
            }
        }
        self.tail = node;
        self.len += 1;
    }

    fn pop_back(&mut self) -> Option<Self::Item> {
        if self.tail.is_null() {
            return None;
        }
        if self.head == self.tail {
            return self.pop_front();
        }

        let mut previous = self.head;
        // SAFETY: The queue has at least two nodes. Following `next` from
        // `head` reaches the live tail exactly once, and `&mut self` gives
        // exclusive access to the nodes. Unlink the tail before freeing it.
        unsafe {
            while (*previous).next != self.tail {
                previous = (*previous).next;
            }
            let node = Box::from_raw(self.tail);
            (*previous).next = null_mut();
            self.tail = previous;
            self.len -= 1;
            Some(node.item)
        }
    }

    fn peek_back(&self) -> Option<&Self::Item> {
        // SAFETY: `tail` is null or points to a live node. The reference
        // is tied to `&self`, preventing mutation while it exists.
        unsafe { self.tail.as_ref() }.map(|node| &node.item)
    }

    fn peek_back_mut(&mut self) -> Option<&mut Self::Item> {
        // SAFETY: `tail` is null or points to a live node. The reference
        // is tied to `&mut self`, ensuring exclusive access.
        unsafe { self.tail.as_mut() }.map(|node| &mut node.item)
    }
}

/// An iterator over references to a [`Queue`]'s elements, front to back.
pub struct Iter<'a, T> {
    next_item: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_item.map(|node| {
            // SAFETY: `node.next` is null or points to a live node. The queue
            // is borrowed for `'a`, so no node can be freed or relinked while
            // this reference exists.
            self.next_item = unsafe { node.next.as_ref() };
            &node.item
        })
    }
}

impl<T> Queue<T> {
    /// Returns an iterator over references to the elements, front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            // SAFETY: `head` is null or points to a live node. The iterator
            // borrows `self`, so the nodes stay alive and unchanged while it
            // exists.
            next_item: unsafe { self.head.as_ref() },
        }
    }
}

impl<'a, T> IntoIterator for &'a Queue<T> {
    type Item = &'a T;

    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An owning iterator over a [`Queue`], yielding its elements by value.
pub struct IntoIter<T> {
    list: Queue<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.list.pop_front()
    }
}

impl<T> IntoIterator for Queue<T> {
    type Item = T;

    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { list: self }
    }
}

impl<T> FromIterator<T> for Queue<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = Queue::new();
        for i in iter {
            list.push_front(i);
        }
        list.reverse();
        list
    }
}

impl<T: fmt::Display> fmt::Display for Queue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.head.is_null() {
            return write!(f, "[]");
        }
        for (i, item) in self.iter().enumerate() {
            if i > 0 {
                write!(f, " -> ")?;
            }
            write!(f, "{item}")?;
        }
        Ok(())
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        let mut current = self.head;
        while !current.is_null() {
            // SAFETY: `current` is non-null and was reached by following
            // `next` from `head`, so it points to a live node created by
            // `Box::into_raw`. We read its `next` before the Box is dropped at
            // the end of this iteration, and never visit a node twice.
            let node = unsafe { Box::from_raw(current) };
            current = node.next;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::drain_all;

    use super::*;

    #[test]
    fn push_pop_and_len() {
        let mut list = Queue::new();
        list.push_front(1);
        list.push_front(2);
        assert_eq!(list.len(), 2);
        assert_eq!(list.peek_front(), Some(&2));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(1));
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
    }

    #[test]
    fn push_back_preserves_order() {
        let mut queue = Queue::new();
        queue.push_back(1);
        queue.push_front(0);
        queue.push_back(2);

        assert_eq!(queue.len(), 3);
        assert_eq!(queue.iter().copied().collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(queue.peek_back(), Some(&2));
    }

    #[test]
    fn pop_back_handles_empty_single_and_multiple_nodes() {
        let mut queue = Queue::new();
        assert_eq!(queue.pop_back(), None);
        assert_eq!(queue.len(), 0);

        queue.push_back(String::from("one"));
        assert_eq!(queue.pop_back(), Some(String::from("one")));
        assert!(queue.is_empty());
        assert_eq!(queue.peek_front(), None);
        assert_eq!(queue.peek_back(), None);

        queue.push_back(String::from("one"));
        queue.push_back(String::from("two"));
        queue.push_back(String::from("three"));
        assert_eq!(queue.pop_back(), Some(String::from("three")));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.peek_front().map(String::as_str), Some("one"));
        assert_eq!(queue.peek_back().map(String::as_str), Some("two"));
        queue.push_back(String::from("four"));
        assert_eq!(queue.pop_front(), Some(String::from("one")));
        assert_eq!(queue.pop_back(), Some(String::from("four")));
        assert_eq!(queue.pop_back(), Some(String::from("two")));
        assert_eq!(queue.pop_back(), None);
        assert!(queue.is_empty());
    }

    #[test]
    fn peek_back_does_not_remove_item() {
        let mut queue = Queue::new();
        assert_eq!(queue.peek_back(), None);
        queue.push_back(1);
        queue.push_back(2);

        assert_eq!(queue.peek_back(), Some(&2));
        assert_eq!(queue.peek_back(), Some(&2));
        assert_eq!(queue.len(), 2);
        queue.reverse();
        assert_eq!(queue.peek_back(), Some(&1));
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn peek_back_mut_updates_only_last_item() {
        let mut queue = Queue::new();
        assert_eq!(queue.peek_back_mut(), None);
        queue.push_back(String::from("first"));
        queue.push_back(String::from("last"));

        queue.peek_back_mut().unwrap().push('!');
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.peek_front().map(String::as_str), Some("first"));
        assert_eq!(queue.peek_back().map(String::as_str), Some("last!"));
        assert_eq!(queue.pop_back(), Some(String::from("last!")));
        queue.peek_back_mut().unwrap().push('!');
        assert_eq!(queue.pop_front(), Some(String::from("first!")));
        assert_eq!(queue.peek_back_mut(), None);
    }

    #[test]
    fn reverse() {
        let mut list = Queue::new();
        list.push_front(1);
        list.push_front(2);
        list.reverse();
        assert_eq!(list.len(), 2);
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.len(), 0);
        list.reverse();
        assert_eq!(list.len(), 0);
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        list.reverse();
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(3));
        assert!(list.is_empty());
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn string_push_pop_and_len() {
        let mut list: Queue<String> = Queue::new();
        list.push_front(String::from("1"));
        list.push_front(String::from("2"));
        assert_eq!(list.len(), 2);
        assert_eq!(list.peek_front(), Some(&String::from("2")));
        assert_eq!(list.pop_front(), Some(String::from("2")));
        assert_eq!(list.pop_front(), Some(String::from("1")));
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.pop_front(), None);
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
    }

    #[test]
    fn iterator_test() {
        let mut list = Queue::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        list.push_front(4);
        list.push_front(5);

        let mut iter: Iter<i32> = list.iter();
        assert_eq!(iter.next(), Some(&5));
        assert_eq!(list.len(), 5);
        assert_eq!(iter.next(), Some(&4));
        assert_eq!(list.len(), 5);
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(list.len(), 5);
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(list.len(), 5);
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(list.len(), 5);
        assert_eq!(iter.next(), None);
        assert_eq!(list.len(), 5);

        let mut v: Vec<i32> = vec![];
        for i in list.iter() {
            v.push(*i);
        }
        assert_eq!(v, vec![5, 4, 3, 2, 1]);
        drain_all(&mut list);
        drain_all(&mut v);
        for i in list.iter() {
            v.push(*i);
        }
        assert_eq!(v, vec![]);
    }

    #[test]
    fn into_iterator_test() {
        let mut list = Queue::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        list.push_front(4);
        list.push_front(5);

        let mut v: Vec<i32> = vec![];
        for i in &list {
            v.push(*i);
        }
        assert_eq!(list.len(), 5);
        assert_eq!(v, vec![5, 4, 3, 2, 1]);
        drain_all(&mut list);
        drain_all(&mut v);
        for i in &list {
            v.push(*i);
        }
        assert_eq!(v, vec![]);
    }

    #[test]
    fn from_iter_test() {
        let mut list: Queue<usize> = (1..=5).collect();
        assert_eq!(
            list.iter().copied().collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
        assert_eq!(list.len(), 5);
        drain_all(&mut list);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![]);
    }

    #[test]
    fn display_test() {
        let list: Queue<usize> = (1..=5).collect();
        assert_eq!(format!("{}", list), "1 -> 2 -> 3 -> 4 -> 5");
        let empty_list: Queue<usize> = Queue::new();
        assert_eq!(format!("{}", empty_list), "[]");
    }

    #[test]
    fn owned_into_iterator_test() {
        let list: Queue<usize> = (1..=5).collect();
        assert_eq!(
            list.into_iter().collect::<Vec<usize>>(),
            vec![1, 2, 3, 4, 5]
        );
        let list2: Queue<usize> = Queue::new();
        assert_eq!(list2.into_iter().collect::<Vec<usize>>(), vec![]);

        let str_list: Queue<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!(
            str_list.into_iter().collect::<Vec<String>>(),
            vec!["1", "2", "3", "4", "5"]
        );
    }

    #[test]
    #[cfg_attr(miri, ignore)] // a million nodes is far too slow under Miri
    fn drop_large_and_partial() {
        let list: Queue<usize> = (0..1_000_000).collect();
        let mut it = list.into_iter();
        assert_eq!(it.next(), Some(0));
        assert_eq!(it.next(), Some(1));

        drop(it);
    }
}
