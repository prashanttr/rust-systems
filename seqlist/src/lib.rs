//! A generic singly linked list and a front-access sequence trait.
//!
//! A singly linked list that can hold elements of any type: integers, strings, your own structs.
//! It must be able to represent an empty list.
//! It should track its length so that asking for the length doesn’t require walking the list.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod list;
pub use list::SinglyLinkedList;
pub use sequence::{Sequence, drain_all};
mod sequence;

#[cfg(test)]
mod tests {}
