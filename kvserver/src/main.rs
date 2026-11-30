use std::time::Duration;

use clap::Parser;
use kvserver::{
    Store, StoreHandle,
    server::{Config, Server},
};

const DEFAULT_ADDR: &str = "127.0.0.1:7878";

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum StoreKind {
    Actor,
    Mutex,
}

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

    /// Store kind (Actor/Mutex).
    #[arg(short, long, value_enum, default_value_t = StoreKind::Mutex)]
    store: StoreKind,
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

    match args.store {
        StoreKind::Actor => {
            Server::new(config, StoreHandle::new())
                .run(&args.address)
                .await
        }
        StoreKind::Mutex => Server::new(config, Store::new()).run(&args.address).await,
    }
    // kvserver::server::run(&args.address).await;
    // kvserver::actor_server::ActorServer::new(config)
    //     .run(&args.address)
    //     .await;
}
