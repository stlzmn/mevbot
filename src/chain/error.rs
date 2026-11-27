#[derive(Debug, thiserror::Error)]
pub enum ChainError {
    #[error("Failed to fetch onchain storage info")]
    SlotInfoFetch,
}
