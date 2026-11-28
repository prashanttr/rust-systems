use crate::protocol::ParseError;

#[derive(Debug, thiserror::Error)]
pub enum KvError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error("line too long (max {max} bytes)")]
    LineTooLong { max: usize },
    #[error("connection idle for too long")]
    IdleTimeout,
    #[error("store unavailable")]
    StoreUnavailable,
}
