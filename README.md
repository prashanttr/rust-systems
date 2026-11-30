# seqlist

[![CI](https://github.com/prashanttr/rust-prod-practice/actions/workflows/ci.yml/badge.svg)](https://github.com/prashanttr/rust-prod-practice/actions/workflows/ci.yml)

Generic linked lists in Rust, built as a learning project with production
practices: two list implementations behind a shared trait, unit and
property-based tests, Miri checks for the `unsafe` code, Criterion benchmarks,
and CI.

- **`SinglyLinkedList<T>`**: a safe, `Box`-linked list with O(1) push and pop
  at the front.
- **`Queue<T>`**: a raw-pointer list with a tail pointer, giving O(1)
  `push_back` and `pop_front` (FIFO). All `unsafe` code in the crate lives here.
- **`Sequence` / `BackSequence`**: traits for front and back operations,
  implemented by both lists (and `Sequence` by `Vec`).

## Usage

```rust
use seqlist::{BackSequence, Queue, Sequence, SinglyLinkedList, drain_all};

// A singly linked list: push and pop at the front.
let mut list: SinglyLinkedList<i32> = (1..=3).collect();
list.push_front(0);
assert_eq!(list.to_string(), "0 -> 1 -> 2 -> 3");
assert_eq!(list.pop_front(), Some(0));
list.reverse();
assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![3, 2, 1]);

// A FIFO queue: push at the back, pop at the front, both O(1).
let mut queue = Queue::new();
queue.push_back("a");
queue.push_back("b");
queue.push_front("start");
assert_eq!(queue.peek_back(), Some(&"b"));
assert_eq!(queue.pop_front(), Some("start"));
for item in &queue {
    println!("{item}");
}

// Generic code works with any Sequence, including Vec.
let mut v = vec![1, 2, 3];
assert_eq!(drain_all(&mut v), vec![1, 2, 3]);
assert_eq!(drain_all(&mut queue), vec!["a", "b"]);
```

## API and costs

| Operation | `SinglyLinkedList` | `Queue` | `Vec` (via `Sequence`) |
|---|---|---|---|
| `push_front` / `pop_front` | O(1) | O(1) | O(n) |
| `peek_front` / `peek_front_mut` | O(1) | O(1) | O(1) |
| `push_back` | not available | O(1) | not implemented |
| `pop_back` | not available | **O(n)**: walks from the head | not implemented |
| `peek_back` / `peek_back_mut` | not available | O(1) | not implemented |
| `len` | O(1) | O(1) | O(1) |
| `reverse` | O(n), in place | O(n), in place | O(n), in place |

Both lists also implement:

- `iter()` and `for x in &list` (borrowing iteration)
- `for x in list` / `into_iter()` (owning iteration, consumes the list)
- `FromIterator`, so `(1..=5).collect::<Queue<_>>()` works
- `Display` (`1 -> 2 -> 3`, or `[]` when empty) when `T: Display`
- `Default`
- an iterative `Drop`, so dropping a list of millions of nodes doesn't
  overflow the stack

`drain_all(&mut s)` pops every element of any `Sequence` and returns them in
order.

## Safety

`SinglyLinkedList` uses no `unsafe` code. The crate is compiled with
`#![deny(unsafe_code)]`, and only the `queue` module is allowed to use it.

`Queue` manages nodes with `Box::into_raw` and `Box::from_raw`. Its invariants
are documented on the type, and every `unsafe` block has a `// SAFETY:` comment
explaining why it upholds them (enforced by
`clippy::undocumented_unsafe_blocks`). It has been checked with:

- unit tests and a property-based model test against `VecDeque`
- **Miri** (undefined behavior, aliasing violations, leaks)
- **Valgrind** (invalid reads and writes, leaks)
- a drop-counting test (every element dropped exactly once)

## Testing

```bash
cargo test                                  # unit, integration and property tests
cargo clippy --all-targets -- -D warnings   # lints, warnings as errors

# Miri, for the unsafe code (needs nightly)
rustup toolchain install nightly --component miri
cargo +nightly miri test --lib queue::
PROPTEST_CASES=10 MIRIFLAGS="-Zmiri-disable-isolation" \
    cargo +nightly miri test --test behavior
```

`tests/behavior.rs` runs random sequences of up to 200 operations against
each list, checked step by step against `Vec` or `VecDeque` as a reference
model. On failure, proptest shrinks the input to a minimal reproduction.

The million-node tests are skipped under Miri (`#[cfg_attr(miri, ignore)]`)
because Miri is too slow for them.

## Benchmarks

```bash
cargo bench
open target/criterion/report/index.html   # charts
```

Results on an Apple Silicon Mac (Criterion means):

**`push_front`, n items into an empty sequence**

| n | List | Vec | Faster |
|---|---|---|---|
| 100 | 1.52 µs | 0.61 µs | Vec, 2.5x |
| 1,000 | 15.1 µs | 21.4 µs | List, 1.4x |
| 10,000 | 153 µs | 1,805 µs | List, 12x |

The list is O(1) per push (about 15 ns, mostly the allocation), while `Vec`
shifts every element on each `insert(0, ..)`, so it's O(n²) overall. `Vec`
still wins at small sizes, where one cheap `memmove` beats a separate
allocation per node.

**Iteration, summing every element**

| n | List per element | Vec per element | Vec faster by |
|---|---|---|---|
| 100 | 0.76 ns | 0.051 ns | 15x |
| 1,000 | 0.90 ns | 0.052 ns | 17x |
| 10,000 | 0.93 ns | 0.059 ns | 16x |

Both are O(n), but `Vec`'s contiguous memory lets the compiler vectorize the
sum, while the list follows a pointer per node, a serial chain of dependent
loads.

## Layout

```
src/
  lib.rs        crate root: lints, modules, re-exports
  list.rs       SinglyLinkedList (safe, Box links)
  queue.rs      Queue (raw pointers, tail pointer)
  sequence.rs   Sequence and BackSequence traits, Vec impl, drain_all
tests/
  behavior.rs   proptest model tests
benches/
  sequence.rs   Criterion benchmarks
```

C bindings for `Queue` are in the separate `seqlist-ffi` crate.

## Results

Both store implementations run behind the same generic `Server<S: KvStore>`, so the
store is the only difference between them. On a 14-core MacBook Pro over loopback,
they sustain the same throughput with the same latency.

### Store comparison (100 connections, 2M requests, 80% GET)

| Store | Throughput | p50 | p90 | p99 |
|---|---|---|---|---|
| Mutex (`Arc<Mutex<HashMap>>`) | 186k req/s | 531 µs | 585 µs | 675 µs |
| Actor (`mpsc` + `oneshot`) | 186k req/s | 532 µs | 587 µs | 675 µs |

The actor uses slightly more server CPU at the same throughput. Every request is
handed to the actor task and the reply handed back, which costs two cross-task
wake-ups that the mutex store doesn't pay.

### Scaling with concurrency (actor store)

| Connections | Throughput | p50 |
|---|---|---|
| 1 | 55k req/s | 16 µs |
| 10 | 165k req/s | 57 µs |
| 100 | 186k req/s | 531 µs |
| 1000 | 180k req/s | 5.5 ms |

Throughput levels off at about 180k req/s from 10 connections onwards. Beyond that
point, extra connections only add queueing time: latency grows in proportion to the
number of connections, as Little's law predicts (throughput ≈ connections ÷ latency).
Even at 1000 connections, p99 stays within 10% of p50, so no client is starved.

### Takeaways

- **Socket I/O dominates the cost of each request.** The server spends roughly
  25 µs of CPU per request, almost all of it in system calls and task scheduling.
  The store's share is under 1 µs, too small to show up in throughput.
- **The mutex store wins here.** It's simpler and slightly cheaper in CPU, with
  identical throughput and latency.
- **The actor would pay off if the store needed async work**, such as persistence
  or replication. A task can own an async resource; a `std::sync::Mutex` can't be
  held across an `.await`.

### Reproducing

```sh
cargo run --release -p kvserver -- --store mutex      # or --store actor
cargo run --release -p kvserver --example loadgen -- -c 100 -n 20000
```

`loadgen` is closed-loop: each connection waits for a reply before sending the next
command. It measures latency under a fixed number of clients, not under a fixed
arrival rate. The client and server share one machine, so treat the numbers as
relative rather than as absolute capacity.