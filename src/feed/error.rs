use std::path::PathBuf;

use alloy::primitives::Address;

#[derive(Debug, thiserror::Error)]
pub enum FeedError {
    #[error("websocket closed")]
    Disconnected,
    #[error("pool {pool} returned malformed slot0")]
    MalformedSlot0 { pool: Address },
    #[error("rpc error")]
    Rpc(#[from] alloy::transports::TransportError),
    #[error("feed request error")]
    FeedRequest(#[from] reqwest::Error),
    #[error("failed to open file {path}: {source}")]
    OpenFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to index data to file")]
    IndexSave,
    #[error("failed to parse feed data")]
    FeedDataParse,
}
