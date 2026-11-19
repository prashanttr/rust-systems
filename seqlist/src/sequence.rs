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

    /// Length of the sequence.
    fn len(&self) -> usize;

    /// Check if sequence is empty.
    fn is_empty(&self) -> bool { self.len() == 0 }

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
        if self.is_empty() { None } else { Some(self.remove(0)) }
    }

    fn peek_front(&self) -> Option<&Self::Item> {
        self.first()
    }

    fn len(&self) -> usize {
        self.len()
    }

    /// Reverses the Vec - O(n)
    fn reverse(&mut self) {
        self.as_mut_slice().reverse();
    }
}

#[cfg(test)]
mod tests {
    use crate::sequence::Sequence;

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

}