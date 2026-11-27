#[derive(Debug, thiserror::Error)]
pub enum ChainError {
    #[error("Failed to fetch onchain storage info")]
    SlotInfoFetch,
    #[error("Failed to fetch pool reserves")]
    PoolReservesFetch,
}
