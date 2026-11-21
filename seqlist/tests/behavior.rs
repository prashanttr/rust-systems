use proptest::prelude::*;
use seqlist::{Sequence, SinglyLinkedList, drain_all};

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
}
