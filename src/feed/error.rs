use std::path::PathBuf;

use alloy::primitives::Address;

use crate::gecko::PoolRegistryState;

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
    IndexSave(#[from] tokio::io::Error),
    #[error("failed to index data to file")]
    DeserializeError,
    #[error("parse: {0}")]
    FeedDataParse(#[from] serde_json::Error),
    #[error("failed to send price pair update")]
    PricePairUpdate { swap0: Address, swap1: Address },
    #[error("failed to fetch swaps slot")]
    SwapsSlots,
    #[error("failed to update pool registry: {0}")]
    PoolStateUpdate(#[from] tokio::sync::watch::error::SendError<PoolRegistryState>),
}
