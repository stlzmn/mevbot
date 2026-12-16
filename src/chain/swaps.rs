use std::sync::Arc;

use alloy::network::Network;
use alloy::primitives::U256;
use alloy::providers::Provider;
use revm::primitives::Address;

use crate::{ChainError, PoolPrice, get_reserves};

pub struct V2;

impl V2 {
    pub async fn price<P: Provider<N>, N: Network>(
        &self,
        p: Arc<P>,
        address: Address,
    ) -> Result<PoolPrice, ChainError> {
        let Ok((x, y, _)) = get_reserves(p, address).await else {
            return Err(ChainError::PoolReservesFetch);
        };

        let price = y.checked_div(x);
        Ok(PoolPrice(price.map(U256::from)))
    }
}
pub struct V3;

impl V3 {
    pub async fn price<P: Provider<N>, N: Network>(
        &self,
        p: Arc<P>,
        address: Address,
    ) -> Result<PoolPrice, ChainError> {
        let Ok((x, y, _)) = get_reserves(p, address).await else {
            return Err(ChainError::PoolReservesFetch);
        };

        let price = y.checked_div(x);
        Ok(PoolPrice(price.map(U256::from)))
    }
}

pub struct V4;

impl V4 {
    pub async fn price<P: Provider<N>, N: Network>(
        &self,
        p: Arc<P>,
        address: Address,
    ) -> Result<PoolPrice, ChainError> {
        let Ok((x, y, _)) = get_reserves(p, address).await else {
            return Err(ChainError::PoolReservesFetch);
        };

        let price = y.checked_div(x);
        Ok(PoolPrice(price.map(U256::from)))
    }
}
