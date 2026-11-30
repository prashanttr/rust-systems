//! Integration tests: start the real server on a free port and talk to it over TCP.
//! Every test runs twice, once per store implementation (see `server_tests!` at the bottom).

use std::{net::SocketAddr, sync::Arc, time::Duration};

use futures::StreamExt;
use kvserver::{
    Store, StoreHandle,
    kv_store::KvStore,
    server::{Config, Server},
};
use tokio::{
    io::AsyncWriteExt,
    net::{
        TcpListener, TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    task::{JoinHandle, JoinSet},
    time::timeout,
};
use tokio_util::codec::{FramedRead, LinesCodec};

/// Upper bound for any single wait, so a broken test fails instead of hanging.
const TEST_TIMEOUT: Duration = Duration::from_secs(5);

// ---------- helpers ----------

/// A server running on a random free port, plus what a test needs to stop it.
struct TestServer<S: KvStore> {
    addr: SocketAddr,
    server: Arc<Server<S>>,
    task: JoinHandle<()>,
}

impl<S: KvStore> TestServer<S> {
    async fn start(store: S) -> Self {
        Self::start_with_config(Config::default(), store).await
    }

    async fn start_with_config(config: Config, store: S) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = Server::new(config, store);
        let task = tokio::spawn({
            let server = Arc::clone(&server);
            async move { server.serve(listener).await }
        });
        Self { addr, server, task }
    }

    /// Cancel the token and check that `serve` actually returns.
    async fn stop(self) {
        self.server.shutdown().await;
        timeout(TEST_TIMEOUT, self.task)
            .await
            .expect("server did not shut down in time")
            .expect("server task panicked");
    }
}

/// A line-based client, framed the same way as the server.
struct Client {
    reader: FramedRead<OwnedReadHalf, LinesCodec>,
    writer: OwnedWriteHalf,
}

impl Client {
    async fn connect(addr: SocketAddr) -> Self {
        let stream = TcpStream::connect(addr).await.unwrap();
        let (reader, writer) = stream.into_split();
        Self {
            reader: FramedRead::new(reader, LinesCodec::new()),
            writer,
        }
    }

    /// Send one command and return the server's one-line reply.
    async fn send(&mut self, line: &str) -> String {
        self.writer
            .write_all(format!("{line}\n").as_bytes())
            .await
            .unwrap();
        timeout(TEST_TIMEOUT, self.reader.next())
            .await
            .expect("timed out waiting for reply")
            .expect("connection closed before reply")
            .expect("error reading reply")
    }

    /// True once the server has closed the connection (EOF or reset).
    async fn is_closed(&mut self) -> bool {
        let next = timeout(TEST_TIMEOUT, self.reader.next())
            .await
            .expect("connection still open after timeout");
        matches!(next, None | Some(Err(_)))
    }
}

// ---------- tests ----------

/// Generates the full test suite as a module, using `$store` to build each test's store.
macro_rules! server_tests {
    ($name:ident, $store:expr) => {
        mod $name {
            use super::*;

            #[tokio::test]
            async fn full_protocol_session() {
                let server = TestServer::start($store).await;
                let mut c = Client::connect(server.addr).await;

                assert_eq!(c.send("PING").await, "PONG");
                assert_eq!(c.send("SET name prashant").await, "OK");
                assert_eq!(c.send("GET name").await, "VALUE prashant");
                assert_eq!(c.send("GET missing").await, "NOT_FOUND");
                assert_eq!(c.send("DEL name").await, "DELETED");
                assert_eq!(c.send("DEL name").await, "NOT_FOUND");

                // Errors keep the connection open.
                assert_eq!(c.send("FOO").await, "ERR unknown command");
                assert_eq!(c.send("GET").await, "ERR wrong number of arguments");
                assert_eq!(c.send("").await, "ERR empty command");
                assert_eq!(c.send("PING").await, "PONG");

                server.stop().await;
            }

            #[tokio::test]
            async fn clients_share_the_same_data() {
                let server = TestServer::start($store).await;
                let mut a = Client::connect(server.addr).await;
                let mut b = Client::connect(server.addr).await;

                assert_eq!(a.send("SET k v").await, "OK");
                assert_eq!(b.send("GET k").await, "VALUE v");

                server.stop().await;
            }

            #[tokio::test]
            async fn quit_closes_the_connection() {
                let server = TestServer::start($store).await;
                let mut c = Client::connect(server.addr).await;

                assert_eq!(c.send("QUIT").await, "BYE");
                assert!(c.is_closed().await);

                server.stop().await;
            }

            #[tokio::test]
            async fn many_concurrent_clients() {
                let server = TestServer::start($store).await;
                let addr = server.addr;
                let mut clients = JoinSet::new();

                for i in 0..50 {
                    clients.spawn(async move {
                        let mut c = Client::connect(addr).await;
                        assert_eq!(c.send(&format!("SET k{i} v{i}")).await, "OK");
                        assert_eq!(c.send(&format!("GET k{i}")).await, format!("VALUE v{i}"));
                    });
                }
                // join_all panics if any client task panicked, so a failed assert fails the test.
                clients.join_all().await;

                server.stop().await;
            }

            #[tokio::test]
            async fn overlong_line_closes_the_connection() {
                let server = TestServer::start($store).await;
                let mut c = Client::connect(server.addr).await;

                let long_value = "x".repeat(5000);
                c.writer
                    .write_all(format!("SET k {long_value}\n").as_bytes())
                    .await
                    .unwrap();
                assert!(c.is_closed().await);

                server.stop().await;
            }

            #[tokio::test]
            async fn shutdown_closes_idle_connections() {
                let server = TestServer::start($store).await;
                let mut c = Client::connect(server.addr).await;
                assert_eq!(c.send("PING").await, "PONG");

                // The client is idle; stop() must still return promptly, not after the idle timeout.
                server.stop().await;
                assert!(c.is_closed().await);
            }

            #[tokio::test]
            async fn idle_connection_times_out() {
                let config = Config::new(4096, Duration::from_millis(200), 1000);
                let server = TestServer::start_with_config(config, $store).await;
                let mut c = Client::connect(server.addr).await;
                assert_eq!(c.send("PING").await, "PONG");

                assert!(c.is_closed().await); // closes after ~200 ms, well inside TEST_TIMEOUT
                server.stop().await;
            }
        }
    };
}

server_tests!(actor, StoreHandle::new());
server_tests!(mutex, Store::new());
