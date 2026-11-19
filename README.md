Problem: a generic linked list and a sequence abstraction

Goal: build a singly linked list that works with any element type, define a trait describing “a sequence you can push to and pop from the front”, and make both your list and Rust’s built-in vector satisfy that trait.

Checkpoint 1: The list
A singly linked list that can hold elements of any type: integers, strings, your own structs.
It must be able to represent an empty list.
It should track its length so that asking for the length doesn’t require walking the list.
Checkpoint 2: The trait

Define a trait for a front-accessible sequence that supports:

adding an element at the front
removing and returning the front element, or nothing if empty
looking at the front element without removing it
the number of elements
whether it’s empty. Give this one a default implementation in terms of the length, so implementors get it for free.
reversing the sequence in place, in linear time, without allocating new nodes

The element type should be declared by each implementor of the trait, not passed in by every caller.

Implement the trait for your list and for Rust’s standard vector (treat index 0 as the front).

Checkpoint 3: Generic code

Write a function that takes any type implementing your trait, removes all its elements from the front, and returns them in order as a vector. It must work unchanged with both your list and a vector.

Checkpoint 4: Making the list feel built-in

Using standard library traits:

An empty list can be created with Rust’s standard “default value” mechanism.
You can iterate over the list by reference without consuming it.
You can build a list by collecting from any iterator, and the order is preserved: collecting 1 through 5 gives a list whose front is 1.
The list can be printed as 1 -> 2 -> 3, and an empty list prints as []. Printing should be available only when the elements themselves are printable.
Dropping a list of one million elements must not crash.
Stretch
Iterating over the list in a for loop, both by reference and by consuming it.
Getting a mutable reference to the front element.
Behaviors to test
Push 1, push 2: length is 2, the front is 2, popping gives 2, then 1, then nothing.
Reversing an empty list and a one-element list both work.
Collect 1 to 5, reverse: iteration gives 5, 4, 3, 2, 1.
A list of strings works the same as a list of integers.
Draining a reversed list and a reversed vector with the same generic function gives the same result.
A million-element list can be created and dropped.

Send it over at each checkpoint, or whenever you get stuck, and we’ll go through it.