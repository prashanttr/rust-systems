//! Checkpoint 2: The trait
//!
//! Define a trait for a front-accessible sequence that supports:
//!
//! adding an element at the front
//! removing and returning the front element, or nothing if empty
//! looking at the front element without removing it
//! the number of elements
//! whether it’s empty. Give this one a default implementation in terms of the length, so implementors get it for free.
//! reversing the sequence in place, in linear time, without allocating new nodes
//!
//! The element type should be declared by each implementor of the trait, not passed in by every caller.
//!
//! Implement the trait for your list and for Rust’s standard vector (treat index 0 as the front).

/// A sequence that supports adding, removing and inspecting elements at the front.
pub trait Sequence {
    /// The item within the sequence.
    type Item;

    /// Add to the front of the sequence.
    fn push_front(&mut self, item: Self::Item);

    /// Pop the first element in the sequence.
    fn pop_front(&mut self) -> Option<Self::Item>;

    /// Peek into the front of the sequence.
    fn peek_front(&self) -> Option<&Self::Item>;

    /// Peek into the front of the sequence and return mutable option.
    fn peek_front_mut(&mut self) -> Option<&mut Self::Item>;

    /// Length of the sequence.
    fn len(&self) -> usize;

    /// Check if sequence is empty.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Reverse the sequence in place.
    fn reverse(&mut self);
}

impl<T> Sequence for Vec<T> {
    type Item = T;

    /// Adds to the front of the Vec - O(n)
    fn push_front(&mut self, item: Self::Item) {
        self.insert(0, item);
    }

    /// Removes from the front of the Vec - O(n)
    fn pop_front(&mut self) -> Option<Self::Item> {
        if self.is_empty() {
            None
        } else {
            Some(self.remove(0))
        }
    }

    fn peek_front(&self) -> Option<&Self::Item> {
        self.first()
    }

    fn peek_front_mut(&mut self) -> Option<&mut Self::Item> {
        self.first_mut()
    }

    fn len(&self) -> usize {
        self.len()
    }

    /// Reverses the Vec - O(n)
    fn reverse(&mut self) {
        self.as_mut_slice().reverse();
    }
}

// Checkpoint 3: Generic code
// Write a function that takes any type implementing your trait, removes all its elements from the front, and returns them in order as a vector. It must work unchanged with both your list and a vector.
/// Removes every element from the front of sequence, returning them in order.
pub fn drain_all<S: Sequence>(sequence: &mut S) -> Vec<S::Item> {
    let mut v = Vec::with_capacity(sequence.len());
    while let Some(item) = sequence.pop_front() {
        v.push(item);
    }
    v
}

/// A sequence that also supports adding, removing and inspecting at the back.
pub trait BackSequence: Sequence {
    /// Adds an element at the back.
    fn push_back(&mut self, item: Self::Item);

    /// Removes an element at the back.
    fn pop_back(&mut self) -> Option<Self::Item>;

    /// Peek into the back of the sequence.
    fn peek_back(&self) -> Option<&Self::Item>;

    /// Peek into the back of the sequence and return mutable option.
    fn peek_back_mut(&mut self) -> Option<&mut Self::Item>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Queue, SinglyLinkedList, sequence::Sequence};

    #[test]
    fn push_pop_and_len() {
        let mut v: Vec<i32> = Vec::new();
        v.push_front(1);
        v.push_front(2);
        assert_eq!(v.len(), 2);
        assert_eq!(v.peek_front(), Some(&2));
        assert_eq!(v.pop_front(), Some(2));
        assert_eq!(v.pop_front(), Some(1));
        assert!(Sequence::is_empty(&v));
        assert_eq!(Sequence::len(&v), 0);
        assert_eq!(v.pop_front(), None);
        assert_eq!(Sequence::len(&v), 0);
        assert!(Sequence::is_empty(&v));
    }

    #[test]
    fn reverse() {
        let mut v = Vec::new();
        v.push_front(1);
        v.push_front(2);
        Sequence::reverse(&mut v);
        assert_eq!(Sequence::len(&v), 2);
        assert_eq!(v.pop_front(), Some(1));
        assert_eq!(v.pop_front(), Some(2));
        assert_eq!(Sequence::len(&v), 0);
        assert!(Sequence::is_empty(&v));
        assert_eq!(v.pop_front(), None);
        assert_eq!(Sequence::len(&v), 0);
        Sequence::reverse(&mut v);
        assert_eq!(Sequence::len(&v), 0);
        v.push_front(1);
        v.push_front(2);
        v.push_front(3);
        Sequence::reverse(&mut v);
        assert_eq!(v.pop_front(), Some(1));
        assert_eq!(v.pop_front(), Some(2));
        assert_eq!(v.pop_front(), Some(3));
        assert!(Sequence::is_empty(&v));
        assert_eq!(v.pop_front(), None);
        assert_eq!(Sequence::len(&v), 0);
    }

    #[test]
    fn string_push_pop_and_len() {
        let mut v = Vec::new();
        v.push_front(String::from("1"));
        v.push_front(String::from("2"));
        assert_eq!(Sequence::len(&v), 2);
        assert_eq!(v.peek_front(), Some(&String::from("2")));
        assert_eq!(v.pop_front(), Some(String::from("2")));
        assert_eq!(v.pop_front(), Some(String::from("1")));
        assert!(Sequence::is_empty(&v));
        assert_eq!(Sequence::len(&v), 0);
        assert_eq!(v.pop_front(), None);
        assert_eq!(Sequence::len(&v), 0);
        assert!(Sequence::is_empty(&v));
    }

    #[test]
    fn test_drain_all() {
        let mut list = SinglyLinkedList::new();
        let mut v = Vec::new();
        list.push_front(1);
        v.push_front(1);
        list.push_front(2);
        v.push_front(2);
        list.push_front(3);
        v.push_front(3);
        list.push_front(4);
        v.push_front(4);
        list.push_front(5);
        v.push_front(5);
        let result = drain_all(&mut list);
        assert_eq!(result, drain_all(&mut v));
        assert_eq!(result, vec![5, 4, 3, 2, 1]);
        assert!(v.is_empty());
        assert!(list.is_empty());
    }

    #[test]
    fn test_peek_front_mut() {
        let mut list: SinglyLinkedList<usize> = (1..=5).collect();
        if let Some(front) = list.peek_front_mut() {
            *front = 42;
        }
        assert_eq!(list.peek_front(), Some(&42));

        let mut v: Vec<usize> = (1..=5).collect();
        if let Some(front) = v.peek_front_mut() {
            *front = 42;
        }
        assert_eq!(v.peek_front(), Some(&42));
        assert_eq!(SinglyLinkedList::<usize>::new().peek_front_mut(), None);
    }

    #[test]
    fn queue_back_operations_preserve_links_and_length() {
        let mut queue = Queue::new();
        assert_eq!(queue.pop_back(), None);
        assert_eq!(queue.peek_back(), None);
        assert_eq!(queue.peek_back_mut(), None);

        queue.push_back(String::from("one"));
        assert_eq!(queue.peek_back().map(String::as_str), Some("one"));
        assert_eq!(queue.pop_back().as_deref(), Some("one"));
        assert!(queue.is_empty());

        queue.push_back(String::from("one"));
        queue.push_back(String::from("two"));
        queue.push_back(String::from("three"));
        queue.peek_back_mut().unwrap().push('!');
        assert_eq!(queue.pop_back().as_deref(), Some("three!"));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.peek_back().map(String::as_str), Some("two"));
        queue.push_back(String::from("four"));
        queue.reverse();
        assert_eq!(queue.pop_back().as_deref(), Some("one"));
        assert_eq!(queue.pop_front().as_deref(), Some("four"));
        assert_eq!(queue.pop_back().as_deref(), Some("two"));
        assert!(queue.is_empty());
        queue.push_front(String::from("again"));
        assert_eq!(queue.peek_back().map(String::as_str), Some("again"));
        assert_eq!(queue.pop_back().as_deref(), Some("again"));
        assert_eq!(queue.pop_back(), None);
    }

}
