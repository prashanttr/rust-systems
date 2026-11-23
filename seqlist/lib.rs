//! C ABI bindings for `seqlist::Queue<i64>`.

use seqlist::{BackSequence, Queue, Sequence};

/// Opaque handle: C only ever sees a pointer to this.
pub struct SeqQueue(Queue<i64>);

/// Creates a new, empty queue. Free it with `seq_queue_free`.
#[unsafe(no_mangle)]
pub extern "C" fn seq_queue_new() -> *mut SeqQueue {
    Box::into_raw(Box::new(SeqQueue(Queue::new())))
}

/// Frees a queue. Passing null is allowed and does nothing.
///
/// # Safety
/// `q` must be null or a pointer returned by `seq_queue_new` that has not
/// been freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seq_queue_free(q: *mut SeqQueue) {
    if !q.is_null() {
        // SAFETY: the caller guarantees `q` came from `seq_queue_new` and is live.
        drop(unsafe { Box::from_raw(q) });
    }
}

/// Appends `value` at the back.
///
/// # Safety
/// `q` must be a live pointer from `seq_queue_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seq_queue_push_back(q: *mut SeqQueue, value: i64) {
    // SAFETY: the caller guarantees `q` is live and not used concurrently.
    let q = unsafe { &mut *q };
    q.0.push_back(value);
}

/// Removes the front element into `*out`. Returns true on success,
/// false if the queue was empty (then `*out` is untouched).
///
/// # Safety
/// `q` must be a live pointer from `seq_queue_new`; `out` must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seq_queue_pop_front(q: *mut SeqQueue, out: *mut i64) -> bool {
    // SAFETY: the caller guarantees both pointers are valid.
    let q = unsafe { &mut *q };
    match q.0.pop_front() {
        Some(v) => {
            // SAFETY: the caller guarantees `out` is valid for writes.
            unsafe { *out = v };
            true
        }
        None => false,
    }
}

/// Number of elements.
///
/// # Safety
/// `q` must be a live pointer from `seq_queue_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seq_queue_len(q: *const SeqQueue) -> usize {
    // SAFETY: the caller guarantees `q` is live.
    unsafe { &*q }.0.len()
}
