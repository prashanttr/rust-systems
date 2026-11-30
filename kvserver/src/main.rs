use std::time::Duration;

use clap::Parser;
use kvserver::actor_server::Config;

const DEFAULT_ADDR: &str = "127.0.0.1:7878";

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Address and port in <address>:<port> form
    #[arg(short, long, default_value = DEFAULT_ADDR)]
    address: String,

    /// Max line size in bytes for a single command
    #[arg(short, long, default_value_t = Config::MAX_LINE_BYTES)]
    max_line_size: usize,

    /// Maximum number of connections accepted by the server
    #[arg(short, long, default_value_t = Config::MAX_CONNECTIONS)]
    connections: usize,

    /// Close a connection after this many seconds without a command
    #[arg(short, long, default_value_t = Config::IDLE_TIMEOUT.as_secs())]
    idle_timeout: u64,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    let config = Config::new(
        args.max_line_size,
        Duration::from_secs(args.idle_timeout),
        args.connections,
    );

    kvserver::actor_server::ActorServer::new(config)
        .run(&args.address)
        .await;
}
