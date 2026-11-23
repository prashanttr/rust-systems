//! A generic singly linked list and a front-access sequence trait.
//!
//! A singly linked list that can hold elements of any type: integers, strings, your own structs.
//! It must be able to represent an empty list.
//! It should track its length so that asking for the length doesn’t require walking the list.

#![deny(unsafe_code)]
#![warn(missing_docs)]

mod list;
#[allow(unsafe_code)]
mod queue;
mod sequence;

pub use list::SinglyLinkedList;
pub use queue::Queue;
pub use sequence::{BackSequence, Sequence, drain_all};
