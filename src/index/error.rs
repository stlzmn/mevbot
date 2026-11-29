#[derive(Debug, thiserror::Error)]
pub enum IndexerError {
    #[error("Failed to create pool key from token addresses")]
    PoolKeyCreation,
}
