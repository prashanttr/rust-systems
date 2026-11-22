use proptest::prelude::*;
use seqlist::{BackSequence, Queue, Sequence, SinglyLinkedList, drain_all};
use std::collections::VecDeque;

/// One operation to apply to both sequences.
#[derive(Debug, Clone)]
enum Op {
    PushFront(i32),
    PopFront,
    PeekFront,
    Reverse,
    PeekFrontMut(i32),
}

/// How to generate a random Op.
fn op_strategy() -> impl Strategy<Value = Op> {
    prop_oneof![
        any::<i32>().prop_map(Op::PushFront),
        Just(Op::PopFront),
        Just(Op::PeekFront),
        Just(Op::Reverse),
        any::<i32>().prop_map(Op::PeekFrontMut),
    ]
}

#[derive(Debug, Clone)]
enum QueueOp {
    Front(Op),
    PushBack(i32),
    PopBack,
    PeekBack,
    PeekBackMut(i32),
}

fn queue_op_strategy() -> impl Strategy<Value = QueueOp> {
    prop_oneof![
        op_strategy().prop_map(QueueOp::Front),
        any::<i32>().prop_map(QueueOp::PushBack),
        Just(QueueOp::PopBack),
        Just(QueueOp::PeekBack),
        any::<i32>().prop_map(QueueOp::PeekBackMut),
    ]
}

proptest! {
    #[test]
    fn list_behaves_like_vec(ops in proptest::collection::vec(op_strategy(), 0..200)) {
        let mut list = SinglyLinkedList::new();
        let mut model: Vec<i32> = Vec::new();

        for op in ops {
            match op {
                Op::PushFront(x) => {
                    list.push_front(x);
                    model.push_front(x);
                }
                Op::PopFront => prop_assert_eq!(list.pop_front(), model.pop_front()),
                Op::PeekFront => prop_assert_eq!(list.peek_front(), model.peek_front()),
                Op::Reverse => {
                    list.reverse();
                    Sequence::reverse(&mut model);
                },
                Op::PeekFrontMut(x) => {
                        match (list.peek_front_mut(), model.peek_front_mut()) {
                        (Some(a), Some(b)) => {
                            *a = x;
                            *b = x;
                        }
                        (None, None) => {},
                        _  => prop_assert!(false, "peek_front_mut disagreed on emptiness"),
                    }
                    prop_assert_eq!(list.peek_front(), model.peek_front());
                }
            }
            // After every step, the lengths must agree.
            prop_assert_eq!(list.len(), Sequence::len(&model));
        }

        // At the end, the full contents must agree.
        prop_assert_eq!(drain_all(&mut list), drain_all(&mut model));
    }

    #[test]
    fn queue_behaves_like_vec_deque(ops in proptest::collection::vec(queue_op_strategy(), 0..200)) {
        let mut queue = Queue::new();
        let mut model = VecDeque::new();

        for op in ops {
            match op {
                QueueOp::Front(Op::PushFront(x)) => {
                    queue.push_front(x);
                    model.push_front(x);
                }
                QueueOp::Front(Op::PopFront) => prop_assert_eq!(queue.pop_front(), model.pop_front()),
                QueueOp::Front(Op::PeekFront) => prop_assert_eq!(queue.peek_front(), model.front()),
                QueueOp::Front(Op::Reverse) => {
                    queue.reverse();
                    model.make_contiguous().reverse();
                }
                QueueOp::Front(Op::PeekFrontMut(x)) => {
                    match (queue.peek_front_mut(), model.front_mut()) {
                        (Some(a), Some(b)) => {
                            *a = x;
                            *b = x;
                        }
                        (None, None) => {},
                        _ => prop_assert!(false, "peek_front_mut disagreed on emptiness"),
                    }
                }
                QueueOp::PushBack(x) => {
                    queue.push_back(x);
                    model.push_back(x);
                }
                QueueOp::PopBack => prop_assert_eq!(queue.pop_back(), model.pop_back()),
                QueueOp::PeekBack => prop_assert_eq!(queue.peek_back(), model.back()),
                QueueOp::PeekBackMut(x) => {
                    match (queue.peek_back_mut(), model.back_mut()) {
                        (Some(a), Some(b)) => {
                            *a = x;
                            *b = x;
                        }
                        (None, None) => {},
                        _ => prop_assert!(false, "peek_back_mut disagreed on emptiness"),
                    }
                }
            }

            prop_assert_eq!(queue.len(), model.len());
            prop_assert_eq!(queue.is_empty(), model.is_empty());
            prop_assert_eq!(queue.peek_front(), model.front());
            prop_assert_eq!(queue.peek_back(), model.back());
            prop_assert_eq!(
                queue.iter().copied().collect::<Vec<_>>(),
                model.iter().copied().collect::<Vec<_>>(),
            );
        }

        prop_assert_eq!(drain_all(&mut queue), model.into_iter().collect::<Vec<_>>());
    }
}
