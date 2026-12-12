use alloy::primitives::U256;

use crate::PoolPrices;

pub struct V2;

impl V2 {
    pub async fn price(&self) -> PoolPrices {
        PoolPrices {
            zero_for_one: U256::from(2),
            one_for_zero: U256::from(2),
        }
    }
}
pub struct V3;

impl V3 {
    pub async fn price(&self) -> PoolPrices {
        PoolPrices {
            zero_for_one: U256::from(3),
            one_for_zero: U256::from(3),
        }
    }
}

pub struct V4;

impl V4 {
    pub async fn price(&self) -> PoolPrices {
        PoolPrices {
            zero_for_one: U256::from(4),
            one_for_zero: U256::from(4),
        }
    }
}
