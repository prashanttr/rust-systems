use std::{sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream, tcp::OwnedWriteHalf},
    sync::Semaphore,
    task::JoinSet,
    time::timeout,
};
use tokio_util::{codec::{self, FramedRead}, sync::CancellationToken};
use tracing::{Instrument, debug, error, info, warn};

use crate::{actor::StoreHandle, error::KvError, protocol::Command};

const MAX_LINE_BYTES: usize = 4096;
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_CONNECTIONS: usize = 1000;

pub struct ActorServer {}

impl ActorServer {
    pub async fn run(addr: &str) {
        let store = StoreHandle::new();
        let listener = TcpListener::bind(addr).await.expect("Failed to bind");
        let semaphore = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let mut connections = JoinSet::new();
        let shutdown = CancellationToken::new();

        tokio::select! {
            _ = Self::accept_loop(&listener, &store, &semaphore, &mut connections, &shutdown) => {}
            _ = tokio::signal::ctrl_c() => info!("shutting down"),
        }

        shutdown.cancel();
        // accept loop is gone; wait for in-flight connections
        while connections.join_next().await.is_some() {}
    }

    async fn accept_loop(
        listener: &TcpListener,
        store: &StoreHandle,
        semaphore: &Arc<Semaphore>,
        connections: &mut JoinSet<()>,
        shutdown: &CancellationToken
    ) {
        loop {
            while connections.try_join_next().is_some() {} // reap finished
            let permit = semaphore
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
            let store = store.clone();
            let shutdown = shutdown.clone();
            connections.spawn(async move {
                Self::handle_connection(socket, store, shutdown).await;
                drop(permit);
            }.instrument(tracing::info_span!("conn", %addr)),);
        }
    }
    pub async fn handle_connection(socket: TcpStream, store: StoreHandle, shutdown: CancellationToken) {
        if let Err(e) = Self::process_input(socket, store, shutdown).await {
            warn!(error = %e, "connection ended with error");
        }
    }

    async fn process_input(socket: TcpStream, handle: StoreHandle, shutdown: CancellationToken) -> Result<(), KvError> {
        let (reader, mut writer) = socket.into_split();

        let codec = codec::LinesCodec::new_with_max_length(MAX_LINE_BYTES);
        let mut reader = FramedRead::new(reader, codec);
        loop {
            let frame = tokio::select! {
                biased;
                _ = shutdown.cancelled() => return Ok(()),
                res = timeout(IDLE_TIMEOUT, reader.next()) => match res {
                    Ok(Some(frame)) => frame,
                    Ok(None) => break,
                    Err(_) => return Err(KvError::IdleTimeout),
                },
            };

            let line = match frame {
                Ok(line) => line,
                Err(codec::LinesCodecError::MaxLineLengthExceeded) => {
                    return Err(KvError::LineTooLong {
                        max: MAX_LINE_BYTES,
                    });
                }
                Err(codec::LinesCodecError::Io(e)) => return Err(e.into()),
            };
            match Command::parse(&line) {
                Ok(cmd) => {
                    match Self::execute_and_return_wire_response(&cmd, &handle).await {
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

    async fn execute_and_return_wire_response(
        cmd: &Command,
        handle: &StoreHandle,
    ) -> Result<String, KvError> {
        debug!(?cmd, "executing"); 

        Ok(match cmd {
            Command::Get { key } => match handle.get(key).await? {
                Some(value) => format!("VALUE {value}"),
                None => "NOT_FOUND".to_string(),
            },
            Command::Set { key, value } => {
                handle.set(key, value).await?;
                "OK".to_string()
            }
            Command::Del { key } => match handle.delete(key).await? {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn exec_line(line: &str, store: &StoreHandle) -> String {
        let cmd = Command::parse(line).expect("test command should parse");
        ActorServer::execute_and_return_wire_response(&cmd, store)
            .await
            .expect("Failed to execute")
    }

    #[tokio::test]
    async fn ping_returns_pong() {
        let store = StoreHandle::new();
        assert_eq!(exec_line("PING", &store).await, "PONG");
    }

    #[tokio::test]
    async fn quit_returns_bye() {
        let store = StoreHandle::new();
        assert_eq!(exec_line("QUIT", &store).await, "BYE");
    }

    #[tokio::test]
    async fn set_then_get_returns_value() {
        let store = StoreHandle::new();
        assert_eq!(exec_line("SET name prashant", &store).await, "OK");
        assert_eq!(exec_line("GET name", &store).await, "VALUE prashant");
    }

    #[tokio::test]
    async fn get_missing_key_returns_not_found() {
        let store = StoreHandle::new();
        assert_eq!(exec_line("GET missing", &store).await, "NOT_FOUND");
    }

    #[tokio::test]
    async fn set_overwrites_existing_value() {
        let store = StoreHandle::new();
        exec_line("SET k v1", &store).await;
        assert_eq!(exec_line("SET k v2", &store).await, "OK");
        assert_eq!(exec_line("GET k", &store).await, "VALUE v2");
    }

    #[tokio::test]
    async fn del_present_then_missing() {
        let store = StoreHandle::new();
        exec_line("SET k v", &store).await;
        assert_eq!(exec_line("DEL k", &store).await, "DELETED");
        assert_eq!(exec_line("DEL k", &store).await, "NOT_FOUND");
        assert_eq!(exec_line("GET k", &store).await, "NOT_FOUND");
    }

    #[tokio::test]
    async fn keys_are_case_sensitive() {
        let store = StoreHandle::new();
        exec_line("SET Name a", &store).await;
        assert_eq!(exec_line("GET name", &store).await, "NOT_FOUND");
        assert_eq!(exec_line("GET Name", &store).await, "VALUE a");
    }

    #[tokio::test]
    async fn cloned_handles_share_the_same_actor() {
        let store = StoreHandle::new();
        let other = store.clone();
        exec_line("SET k v", &store).await;
        assert_eq!(exec_line("GET k", &other).await, "VALUE v");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_writers_from_many_tasks() {
        let store = StoreHandle::new();
        let mut tasks = tokio::task::JoinSet::new();

        for i in 0..100 {
            let store = store.clone();
            tasks.spawn(async move {
                store.set(&format!("k{i}"), &format!("v{i}")).await.unwrap();
            });
        }
        tasks.join_all().await;

        for i in 0..100 {
            assert_eq!(
                store.get(&format!("k{i}")).await.unwrap(),
                Some(format!("v{i}"))
            );
        }
    }
}
