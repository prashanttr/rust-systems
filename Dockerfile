# syntax=docker/dockerfile:1
# Build from the workspace root:
#   docker build -t kvserver .
#   docker run --rm -p 7878:7878 kvserver

# ---------- build stage ----------
FROM rust:1-slim-bookworm AS builder
WORKDIR /app

# The whole workspace is needed: Cargo resolves every member listed in the root Cargo.toml.
COPY . .

# Cache mounts keep the crate registry and build artifacts between builds,
# so a code change doesn't re-download and recompile every dependency.
# target/ lives in a cache mount, so copy the binary out of it in the same step.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p kvserver \
 && cp target/release/kvserver /usr/local/bin/kvserver

# ---------- runtime stage ----------
FROM debian:bookworm-slim
RUN useradd --system --no-create-home kvserver
COPY --from=builder /usr/local/bin/kvserver /usr/local/bin/kvserver
USER kvserver

EXPOSE 7878
# `docker stop` sends SIGTERM by default; the server shuts down gracefully on SIGINT (Ctrl-C).
STOPSIGNAL SIGINT

ENTRYPOINT ["kvserver"]
# Listen on all interfaces: 127.0.0.1 inside a container is unreachable from outside it.
CMD ["--address", "0.0.0.0:7878"]