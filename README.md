# rust-systems

[![CI](https://github.com/prashanttr/rust-systems/actions/workflows/ci.yml/badge.svg)](https://github.com/prashanttr/rust-systems/actions/workflows/ci.yml)

Systems components in Rust, built from scratch with production practices: tests
(unit, property-based and over real TCP), Miri for `unsafe` code, benchmarks and load
tests, CI, and a container image.

| Crate | What it is |
|---|---|
| [`seqlist`](seqlist/) | Generic linked lists: a safe `Box`-linked list and a raw-pointer queue, behind shared traits. Property-tested against `Vec`/`VecDeque`, checked with Miri and Valgrind, benchmarked with Criterion. |
| [`seqlist-ffi`](seqlist-ffi/) | C bindings for `seqlist`'s queue, built as a `cdylib` and `staticlib`, with a header and an example C program. |
| [`kvserver`](kvserver/) | An async key-value server on Tokio: line protocol, two interchangeable stores (mutex and actor) measured against each other, connection limits, idle timeouts, graceful shutdown, structured logging, a CLI and a Docker image. |

Each crate has its own README with design notes, usage and results.

## Building and testing

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

CI runs the same checks on every push, plus a compile check of the benchmarks and a
Docker build of `kvserver`.

## Running the server

```sh
cargo run --release -p kvserver            # listens on 127.0.0.1:7878
nc localhost 7878                          # then: PING, SET k v, GET k, DEL k, QUIT
```

Or in a container:

```sh
docker build -t kvserver .
docker run --rm -p 7878:7878 kvserver
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
