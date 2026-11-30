use std::{sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream, tcp::OwnedWriteHalf},
    sync::Semaphore,
    task::JoinSet,
    time::timeout,
};
use tokio_util::{
    codec::{self, FramedRead},
    sync::CancellationToken,
};
use tracing::{Instrument, debug, error, info, warn};

use crate::{error::KvError, kv_store::KvStore, protocol::Command};

#[derive(Debug)]
pub struct Config {
    max_line_bytes: usize,
    idle_timeout: Duration,
    max_connections: usize,
}

impl Config {
    pub const MAX_LINE_BYTES: usize = 4096;
    pub const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
    pub const MAX_CONNECTIONS: usize = 1000;

    pub fn new(max_line_bytes: usize, idle_timeout: Duration, max_connections: usize) -> Self {
        Self {
            max_line_bytes,
            idle_timeout,
            max_connections,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_line_bytes: Self::MAX_LINE_BYTES,
            idle_timeout: Self::IDLE_TIMEOUT,
            max_connections: Self::MAX_CONNECTIONS,
        }
    }
}

#[derive(Debug)]
pub struct Server<S: KvStore> {
    config: Config,
    store: S,
    semaphore: Arc<Semaphore>,
    shutdown: CancellationToken,
}

impl<S: KvStore> Server<S> {
    pub fn new(config: Config, store: S) -> Arc<Self> {
        let connections = config.max_connections;
        Arc::new(Self {
            config,
            store,
            semaphore: Arc::new(Semaphore::new(connections)),
            shutdown: CancellationToken::new(),
        })
    }

    pub async fn run(self: &Arc<Self>, addr: &str) {
        let listener = TcpListener::bind(addr).await.expect("Failed to bind");
        let ctrl_c_token = self.shutdown.clone();

        tokio::spawn(async move {
            tokio::signal::ctrl_c().await.ok();
            info!("shutting down");
            ctrl_c_token.cancel();
        });

        self.serve(listener).await;
    }

    pub async fn serve(self: &Arc<Self>, listener: TcpListener) {
        let mut connections = JoinSet::new();
        tokio::select! {
            _ = self.accept_loop(&listener, &mut connections) => {}
            _ = self.shutdown.cancelled() => {},
        }

        self.shutdown.cancel();
        // accept loop is gone; wait for in-flight connections
        while connections.join_next().await.is_some() {}
    }

    async fn accept_loop(self: &Arc<Self>, listener: &TcpListener, connections: &mut JoinSet<()>) {
        loop {
            while connections.try_join_next().is_some() {} // reap finished
            let permit = self
                .semaphore
                .clone()
                .acquire_owned()
                .await
                .expect("semaphore closed");
            let (socket, addr) = match listener.accept().await {
                Ok(conn) => conn,
                Err(e) => {
                    error!("accept error: {e}");
                    continue;
                }
            };
            let server = Arc::clone(self);
            connections.spawn(
                async move {
                    server.handle_connection(socket).await;
                    drop(permit);
                }
                .instrument(tracing::info_span!("conn", %addr)),
            );
        }
    }
    pub async fn handle_connection(&self, socket: TcpStream) {
        if let Err(e) = self.process_input(socket).await {
            warn!(error = %e, "connection ended with error");
        }
    }

    async fn process_input(&self, socket: TcpStream) -> Result<(), KvError> {
        let (reader, mut writer) = socket.into_split();

        let codec = codec::LinesCodec::new_with_max_length(self.config.max_line_bytes);
        let mut reader = FramedRead::new(reader, codec);
        loop {
            let frame = tokio::select! {
                biased;
                _ = self.shutdown.cancelled() => return Ok(()),
                res = timeout(self.config.idle_timeout, reader.next()) => match res {
                    Ok(Some(frame)) => frame,
                    Ok(None) => break,
                    Err(_) => return Err(KvError::IdleTimeout),
                },
            };

            let line = match frame {
                Ok(line) => line,
                Err(codec::LinesCodecError::MaxLineLengthExceeded) => {
                    return Err(KvError::LineTooLong {
                        max: self.config.max_line_bytes,
                    });
                }
                Err(codec::LinesCodecError::Io(e)) => return Err(e.into()),
            };
            match Command::parse(&line) {
                Ok(cmd) => {
                    match self.execute_and_return_wire_response(&cmd).await {
                        Ok(response) => Self::write_response(&mut writer, response).await?,
                        Err(e) => Self::write_response(&mut writer, format!("ERR {}", e)).await?,
                    }
                    if cmd == Command::Quit {
                        break;
                    }
                }
                Err(e) => Self::write_response(&mut writer, format!("ERR {}", e)).await?,
            }
        }
        Ok(())
    }

    async fn execute_and_return_wire_response(&self, cmd: &Command) -> Result<String, KvError> {
        debug!(?cmd, "executing");

        Ok(match cmd {
            Command::Get { key } => match self.store.get(key).await? {
                Some(value) => format!("VALUE {value}"),
                None => "NOT_FOUND".to_string(),
            },
            Command::Set { key, value } => {
                self.store.set(key, value).await?;
                "OK".to_string()
            }
            Command::Del { key } => match self.store.delete(key).await? {
                true => "DELETED".to_string(),
                false => "NOT_FOUND".to_string(),
            },
            Command::Ping => "PONG".to_string(),
            Command::Quit => "BYE".to_string(),
        })
    }

    async fn write_response(writer: &mut OwnedWriteHalf, message: String) -> Result<(), KvError> {
        (*writer).write_all((message + "\n").as_bytes()).await?;
        Ok(())
    }

    pub async fn shutdown(&self) {
        self.shutdown.cancel();
    }
}

#[cfg(test)]
mod tests {
    use crate::StoreHandle;

    use super::*;

    async fn exec_line<S: KvStore>(server: &Server<S>, line: &str) -> String {
        let cmd = Command::parse(line).expect("test command should parse");
        server
            .execute_and_return_wire_response(&cmd)
            .await
            .expect("Failed to execute")
    }

    #[tokio::test]
    async fn ping_returns_pong() {
        let server = Server::new(Config::default(), StoreHandle::new());
        assert_eq!(exec_line(&server, "PING").await, "PONG");
    }

    #[tokio::test]
    async fn quit_returns_bye() {
        let server = Server::new(Config::default(), StoreHandle::new());
        assert_eq!(exec_line(&server, "QUIT").await, "BYE");
    }

    #[tokio::test]
    async fn set_then_get_returns_value() {
        let server = Server::new(Config::default(), StoreHandle::new());
        assert_eq!(exec_line(&server, "SET name prashant").await, "OK");
        assert_eq!(exec_line(&server, "GET name").await, "VALUE prashant");
    }

    #[tokio::test]
    async fn get_missing_key_returns_not_found() {
        let server = Server::new(Config::default(), StoreHandle::new());
        assert_eq!(exec_line(&server, "GET missing").await, "NOT_FOUND");
    }

    #[tokio::test]
    async fn set_overwrites_existing_value() {
        let server = Server::new(Config::default(), StoreHandle::new());
        exec_line(&server, "SET k v1").await;
        assert_eq!(exec_line(&server, "SET k v2").await, "OK");
        assert_eq!(exec_line(&server, "GET k").await, "VALUE v2");
    }

    #[tokio::test]
    async fn del_present_then_missing() {
        let server = Server::new(Config::default(), StoreHandle::new());
        exec_line(&server, "SET k v").await;
        assert_eq!(exec_line(&server, "DEL k").await, "DELETED");
        assert_eq!(exec_line(&server, "DEL k").await, "NOT_FOUND");
        assert_eq!(exec_line(&server, "GET k").await, "NOT_FOUND");
    }

    #[tokio::test]
    async fn keys_are_case_sensitive() {
        let server = Server::new(Config::default(), StoreHandle::new());
        exec_line(&server, "SET Name a").await;
        assert_eq!(exec_line(&server, "GET name").await, "NOT_FOUND");
        assert_eq!(exec_line(&server, "GET Name").await, "VALUE a");
    }
}
