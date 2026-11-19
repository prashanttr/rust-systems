//! Checkpoint 1: The list
//! A singly linked list that can hold elements of any type: integers, strings, your own structs.
//! It must be able to represent an empty list.
//! It should track its length so that asking for the length doesn’t require walking the list.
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
