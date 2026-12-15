use std::sync::Arc;

use alloy::network::Network;
use alloy::primitives::U256;
use alloy::primitives::aliases::U112;
use alloy::providers::Provider;
use revm::primitives::Address;

use crate::ChainError;
use crate::PoolPrices;
use crate::get_reserves;

pub struct V2;

impl V2 {
    pub async fn price<P: Provider<N>, N: Network>(
        &self,
        p: Arc<P>,
        address: Address,
    ) -> Result<PoolPrices, ChainError> {
        let Ok((x, y, _)) = get_reserves(p, address).await else {
            return Err(ChainError::PoolReservesFetch);
        };

        let price = y.wrapping_div(x);
        Ok(PoolPrices {
            zero_for_one: U256::from(price),
            one_for_zero: U256::from(U112::from(1) / price),
        })
    }
}
pub struct V3;

impl V3 {
    pub async fn price(&self, _address: Address) -> Result<PoolPrices, ChainError> {
        Ok(PoolPrices {
            zero_for_one: U256::from(3),
            one_for_zero: U256::from(3),
        })
    }
}

pub struct V4;

impl V4 {
    pub async fn price(&self, _address: Address) -> Result<PoolPrices, ChainError> {
        Ok(PoolPrices {
            zero_for_one: U256::from(4),
            one_for_zero: U256::from(4),
        })
    }
}
