//! Closed-loop load generator for the kvserver line protocol.
//!
//! Start the server in release mode first:
//!     cargo run --release -p kvserver
//! Then, in another terminal:
//!     cargo run --release -p kvserver --example loadgen -- -c 50 -n 2000

use std::{
    io,
    net::SocketAddr,
    time::{Duration, Instant},
};

use clap::Parser;
use futures::StreamExt;
use tokio::{io::AsyncWriteExt, net::TcpStream, task::JoinSet};
use tokio_util::codec::{FramedRead, LinesCodec};

#[derive(Debug, Parser)]
#[command(about = "Closed-loop load generator for kvserver")]
struct Args {
    /// Server address
    #[arg(short, long, default_value = "127.0.0.1:7878")]
    addr: SocketAddr,

    /// Number of concurrent connections
    #[arg(short, long, default_value_t = 10)]
    connections: usize,

    /// Requests sent on each connection
    #[arg(short = 'n', long, default_value_t = 10_000)]
    requests: usize,

    /// Percentage of requests that are GETs; the rest are SETs
    #[arg(short, long, default_value_t = 80)]
    get_percent: usize,

    /// Number of distinct keys to spread requests over
    #[arg(short, long, default_value_t = 1000)]
    keys: usize,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let start = Instant::now();
    let mut tasks = JoinSet::new();
    for id in 0..args.connections {
        tasks.spawn(run_connection(
            id,
            args.addr,
            args.requests,
            args.get_percent,
            args.keys,
        ));
    }

    // Outer `?`: the task panicked. Inner `?`: the connection hit an I/O error.
    let mut latencies = Vec::with_capacity(args.connections * args.requests);
    while let Some(result) = tasks.join_next().await {
        latencies.extend(result??);
    }
    let elapsed = start.elapsed();

    report(&mut latencies, elapsed, args.connections);
    Ok(())
}

/// One client: send `requests` commands one at a time, timing each round trip.
async fn run_connection(
    id: usize,
    addr: SocketAddr,
    requests: usize,
    get_percent: usize,
    keys: usize,
) -> io::Result<Vec<Duration>> {
    let stream = TcpStream::connect(addr).await?;
    // Send each small request immediately instead of letting Nagle's algorithm batch it.
    stream.set_nodelay(true)?;
    let (reader, mut writer) = stream.into_split();
    let mut reader = FramedRead::new(reader, LinesCodec::new());
    let mut latencies = Vec::with_capacity(requests);

    for i in 0..requests {
        // Spread connections over different keys so they don't all hit the same one.
        let key = (id * 7919 + i) % keys;
        let line = if i % 100 < get_percent {
            format!("GET key{key}\n")
        } else {
            format!("SET key{key} value{i}\n")
        };

        let sent = Instant::now();
        writer.write_all(line.as_bytes()).await?;
        let reply = reader
            .next()
            .await
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::UnexpectedEof, "server closed the connection")
            })?
            .map_err(io::Error::other)?;
        latencies.push(sent.elapsed());

        if reply.starts_with("ERR") {
            return Err(io::Error::other(format!("server replied: {reply}")));
        }
    }
    Ok(latencies)
}

fn report(latencies: &mut [Duration], elapsed: Duration, connections: usize) {
    if latencies.is_empty() {
        println!("no requests completed");
        return;
    }
    latencies.sort_unstable();
    let total = latencies.len();
    let percentile = |p: f64| latencies[((total as f64 * p) as usize).min(total - 1)];

    println!("connections: {connections}");
    println!("requests:    {total}");
    println!("elapsed:     {elapsed:.2?}");
    println!(
        "throughput:  {:.0} req/s",
        total as f64 / elapsed.as_secs_f64()
    );
    println!("latency p50: {:.1?}", percentile(0.50));
    println!("latency p90: {:.1?}", percentile(0.90));
    println!("latency p99: {:.1?}", percentile(0.99));
    println!("latency max: {:.1?}", latencies[total - 1]);
}
