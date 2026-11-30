use crate::{actor_store::ActorStore, error::KvError};
use tokio::sync::{mpsc, oneshot};

enum StoreRequest {
    Get {
        key: String,
        reply: oneshot::Sender<Option<String>>,
    },
    Set {
        key: String,
        value: String,
        reply: oneshot::Sender<()>,
    },
    Del {
        key: String,
        reply: oneshot::Sender<bool>,
    },
}

#[derive(Debug)]
pub struct StoreHandle {
    tx: mpsc::Sender<StoreRequest>,
}

impl Default for StoreHandle {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel(16);
        tokio::spawn(Actor::run_actor(rx));
        Self { tx }
    }
}

impl StoreHandle {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel(16);
        tokio::spawn(Actor::run_actor(rx));
        Self { tx }
    }

    async fn request<T>(
        &self,
        make: impl FnOnce(oneshot::Sender<T>) -> StoreRequest,
    ) -> Result<T, KvError> {
        let (reply, reply_rx) = oneshot::channel();
        self.tx
            .send(make(reply))
            .await
            .map_err(|_| KvError::StoreUnavailable)?;
        reply_rx.await.map_err(|_| KvError::StoreUnavailable)
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, KvError> {
        self.request(|reply| StoreRequest::Get {
            key: key.to_string(),
            reply,
        })
        .await
    }

    pub async fn set(&self, key: &str, value: &str) -> Result<(), KvError> {
        self.request(|reply| StoreRequest::Set {
            key: key.to_string(),
            value: value.to_string(),
            reply,
        })
        .await
    }

    pub async fn delete(&self, key: &str) -> Result<bool, KvError> {
        self.request(|reply| StoreRequest::Del {
            key: key.to_string(),
            reply,
        })
        .await
    }
}

#[derive(Debug, Default)]
pub struct Actor {}

impl Actor {
    async fn run_actor(mut rx: mpsc::Receiver<StoreRequest>) {
        let mut store = ActorStore::new();

        while let Some(request) = rx.recv().await {
            match request {
                StoreRequest::Get { key, reply } => {
                    let _ = reply.send(store.get(&key));
                }
                StoreRequest::Set { key, value, reply } => {
                    store.set(&key, &value);
                    let _ = reply.send(());
                }
                StoreRequest::Del { key, reply } => {
                    let _ = reply.send(store.delete(&key));
                }
            }
        }
    }
}
