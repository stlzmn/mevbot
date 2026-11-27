use crate::{Slot0Storage, chain::error::ChainError};
use alloy::{
    network::Network,
    primitives::{Address, U256},
    providers::Provider,
};
use std::sync::Arc;

pub async fn slot0_data<P, N>(p: Arc<P>, address: Address) -> Result<Slot0Storage, ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let storage0: Slot0Storage = p
        .get_storage_at(address, U256::from(0))
        .await
        .map_err(|_| ChainError::SlotInfoFetch)?
        .into();
    Ok(storage0)
}
