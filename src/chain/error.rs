use revm::primitives::Address;

#[derive(Debug, thiserror::Error)]
pub enum ChainError {
    #[error("Failed to fetch onchain storage info")]
    SlotInfoFetch,
    #[error("Failed to fetch pool reserves")]
    PoolReservesFetch,
    #[error("Failed to fetch token address")]
    TokenAddressFetch,
    #[error("Couldn't determine pool {addr} type ")]
    PoolTypeCheck { addr: Address },
    #[error("Failed to estimate fee {0}")]
    FeeEstimate(#[from] eyre::Report),
}
