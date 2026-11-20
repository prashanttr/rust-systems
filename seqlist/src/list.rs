//! A singly linked list that can hold elements of any type: integers, strings, your own structs with the following functionality:
//! - represent an empty list.
//! - track its length so that asking for the length doesn’t require walking the list.
//! - reverse the list.
//! - iterators

use std::fmt;
use crate::sequence::Sequence;

#[derive(Debug)]
struct Node<T> {
    item: T,
    next: Option<Box<Node<T>>>,
}

/// A singly linked list with O(1) push, pop and length at the front.
#[derive(Debug)]
pub struct SinglyLinkedList<T> {
    len: usize,
    head: Option<Box<Node<T>>>,
}

impl<T> Default for SinglyLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SinglyLinkedList<T> {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self { len: 0, head: None }
    }
}

impl<T> Sequence for SinglyLinkedList<T> {
    type Item = T;

    fn push_front(&mut self, item: Self::Item) {
        let node = Node {
            item,
            next: self.head.take(),
        };
        self.head = Some(Box::new(node));
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<Self::Item> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.item
        })
    }

    fn peek_front(&self) -> Option<&Self::Item> {
        self.head.as_ref().map(|node| &node.item)
    }

    fn peek_front_mut(&mut self) -> Option<&mut Self::Item> {
        self.head.as_mut().map(|node| &mut node.item)
    }

    fn len(&self) -> usize {
        self.len
    }

    fn reverse(&mut self) {
        let mut current = self.head.take();
        let mut reverse: Option<Box<Node<T>>> = None;
        while let Some(mut node) = current {
            current = node.next;
            node.next = reverse;
            reverse = Some(node);
        }

        self.head = reverse;
    }
}

/// Iterator for SinglyLinkedList.
pub struct Iter<'a, T> {
    next_item: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_item.map(|node| {
            self.next_item = node.next.as_deref();
            &node.item
        })
    }
}

impl<T> SinglyLinkedList<T> {
    /// Returns an iterator over references to the elements, front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next_item: self.head.as_deref(),
        }
    }
}

impl<'a, T> IntoIterator for &'a SinglyLinkedList<T> {
    type Item = &'a T;

    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
/// An owning iterator over a `SinglyLinkedList`, yielding its elements by value.
pub struct IntoIter<T> {
    list: SinglyLinkedList<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.list.pop_front()
    }
}

impl<T> IntoIterator for SinglyLinkedList<T> {
    type Item = T;

    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { list: self }
    }
}

impl<T> FromIterator<T> for SinglyLinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = SinglyLinkedList::new();
        for i in iter {
            list.push_front(i);
        }
        list.reverse();
        list
    }
}

impl<T: fmt::Display> fmt::Display for SinglyLinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.head.is_none() {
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

impl<T> Drop for SinglyLinkedList<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::drain_all;

    use super::*;

    #[test]
    fn push_pop_and_len() {
        let mut list = SinglyLinkedList::new();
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
    fn reverse() {
        let mut list = SinglyLinkedList::new();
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
        let mut list: SinglyLinkedList<String> = SinglyLinkedList::new();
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
        let mut list = SinglyLinkedList::new();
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
        let mut list = SinglyLinkedList::new();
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
        let mut list: SinglyLinkedList<usize> = (1..=5).collect();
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
        let list: SinglyLinkedList<usize> = (1..=5).collect();
        assert_eq!(format!("{}", list), "1 -> 2 -> 3 -> 4 -> 5");
        let empty_list: SinglyLinkedList<usize> = SinglyLinkedList::new();
        assert_eq!(format!("{}", empty_list), "[]");
    }

    #[test]
    fn owned_into_iterator_test() {
        let list: SinglyLinkedList<usize> = (1..=5).collect();
        assert_eq!(
            list.into_iter().collect::<Vec<usize>>(),
            vec![1, 2, 3, 4, 5]
        );
        let list2: SinglyLinkedList<usize> = SinglyLinkedList::new();
        assert_eq!(
            list2.into_iter().collect::<Vec<usize>>(),
            vec![]
        );

        let str_list: SinglyLinkedList<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!(
            str_list.into_iter().collect::<Vec<String>>(),
            vec!["1", "2", "3", "4", "5"]
        );
    }

    #[test]
    fn drop_large_and_partial() {
        let list: SinglyLinkedList<usize> = (0..1_000_000).collect();
        let mut it = list.into_iter();
        assert_eq!(it.next(), Some(0));
        assert_eq!(it.next(), Some(1));

        drop(it);
    }
}
