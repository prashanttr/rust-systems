# kvserver

An async key-value server built on Tokio, using a simple line protocol over TCP.
It's written as a production-style learning project: hardened against slow or
misbehaving clients, shut down gracefully, tested over real TCP, load tested, and
packaged as a container.

## Features

- **Line protocol** over TCP; usable by hand with `nc`
- **Two interchangeable stores** behind one `KvStore` trait: `Arc<Mutex<HashMap>>`
  and an actor (one task owning the map, reached over `mpsc` + `oneshot`)
- **Limits**: maximum line length, idle timeout, maximum concurrent connections
  (with backpressure: excess clients wait in the OS accept backlog)
- **Graceful shutdown**: stop accepting, wake idle connections, let in-flight
  commands finish, then exit
- **Typed errors** with `thiserror`, and **structured logs** with `tracing`
  (one span per connection, tagged with the client address)
- **CLI** with `clap`; every limit is configurable

## Protocol

One command per line; one response line per command. Commands are case-insensitive;
keys and values are case-sensitive single words.

| Command | Response |
|---|---|
| `PING` | `PONG` |
| `SET key value` | `OK` |
| `GET key` | `VALUE value` or `NOT_FOUND` |
| `DEL key` | `DELETED` or `NOT_FOUND` |
| `QUIT` | `BYE`, then the server closes the connection |

Errors (`ERR empty command`, `ERR unknown command`, `ERR wrong number of arguments`)
keep the connection open. A line over the length limit, or an idle connection, is
closed by the server.

```
$ nc localhost 7878
PING
PONG
SET name prashant
OK
GET name
VALUE prashant
DEL name
DELETED
FOO
ERR unknown command
QUIT
BYE
```

## Running

```sh
cargo run --release -p kvserver -- --help
```

```
Options:
  -a, --address <ADDRESS>              Address and port in <address>:<port> form [default: 127.0.0.1:7878]
  -m, --max-line-size <MAX_LINE_SIZE>  Max line size in bytes for a single command [default: 4096]
  -c, --connections <CONNECTIONS>      Maximum number of connections accepted by the server [default: 1000]
  -i, --idle-timeout <IDLE_TIMEOUT>    Close a connection after this many seconds without a command [default: 60]
  -s, --store <STORE>                  Which store implementation to use [default: mutex] [possible values: actor, mutex]
```

Set the log level with `RUST_LOG`, for example `RUST_LOG=debug` to log every command.

### Docker

From the workspace root:

```sh
docker build -t kvserver .
docker run --rm -p 7878:7878 kvserver
docker run --rm -p 7878:7878 kvserver --address 0.0.0.0:7878 --store actor
```

The image is a multi-stage build: compiled in the Rust image, run from
`debian:bookworm-slim` as a non-root user. Inside the container the server must
listen on `0.0.0.0`, which the image's default arguments do.

## Design

```
main ──> Server<S: KvStore> ──> accept loop ──spawn──> connection task (one per client)
                                     │                      │
                              Semaphore permit         parse ─> execute ─> S::get/set/delete
                                                                                │
                                               Store (mutex)  or  StoreHandle ─mpsc─> actor task
                                                                              <─oneshot─
```

- **`Server<S>` is generic over the store**, so both stores run through identical
  server code and the comparison below measures the store alone.
- **The accept loop acquires a connection permit before `accept()`**, so at the limit
  the server stops accepting instead of piling up tasks.
- **Shutdown is one `CancellationToken`**, owned by the server. Ctrl-C cancels it; the
  accept loop stops, each connection's `select!` (with `biased;`) sees it while
  waiting for its next line, and a `JoinSet` drains the remaining connections.
- **Errors are split by who caused them**: client mistakes get an `ERR` reply and the
  connection stays open; I/O failures, over-long lines and idle timeouts end that
  connection and are logged once at the task boundary.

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

## Testing

```sh
cargo test -p kvserver                  # everything
cargo test -p kvserver --test server    # TCP integration tests only
```

- **Unit tests** for the parser, the stores and command execution.
- **Integration tests** (`tests/server.rs`) start the real server on a free port and
  talk to it over TCP: the full protocol, shared state across clients, 50 concurrent
  clients, `QUIT`, the line limit, the idle timeout and graceful shutdown. A
  `macro_rules!` macro generates the suite once per store, so every test runs
  against both.

## Patterns used

A quick index for finding a working example of each technique.

| Pattern | Where |
|---|---|
| Actor with `mpsc` requests and `oneshot` replies | `src/actor.rs` |
| Generic request helper taking an `FnOnce` closure | `StoreHandle::request` in `src/actor.rs` |
| Async trait with `Send` futures (`impl Future + Send`) | `src/kv_store.rs` |
| Server generic over a trait (static dispatch) | `Server<S>` in `src/server.rs` |
| Typed errors with `thiserror` (`#[from]`, `transparent`) | `src/error.rs` |
| Line framing with a length limit (`FramedRead` + `LinesCodec`) | `process_input` in `src/server.rs` |
| `select!` with `biased;`, idle timeout and cancellation | `process_input` |
| Connection cap with `Semaphore::acquire_owned` | `accept_loop` |
| Graceful shutdown: `CancellationToken` + `JoinSet` drain | `serve` |
| `Arc<Self>` shared with spawned tasks | `accept_loop` |
| Per-connection `tracing` span | `accept_loop` |
| CLI with `clap` derive, defaults from associated constants | `src/main.rs`, `Config` |
| Test suite generated per type with `macro_rules!` | `tests/server.rs` |
| Closed-loop load generator with latency percentiles | `examples/loadgen.rs` |

## Layout

```
src/
  main.rs         CLI: parses options, builds Config, picks the store
  lib.rs          module declarations and re-exports
  protocol.rs     Command and ParseError, the line parser
  error.rs        KvError
  kv_store.rs     the KvStore trait and its two implementations
  store.rs        mutex store: Arc<Mutex<HashMap>>
  actor_store.rs  the map owned by the actor
  actor.rs        StoreHandle and the actor task
  server.rs       Config and the generic Server
tests/
  server.rs       TCP integration tests, run against both stores
examples/
  loadgen.rs      load generator
```
