use crate::Token;
use crate::u256_to_f64;
use alloy::primitives::{Address, U256};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Pool {
    pub address: Address,
    pub token0: Token,
    pub token1: Token,
}

pub struct PoolPrice {
    pub sqrt_price_x96: U256,
    pub decimals_0: u8,
    pub decimals_1: u8,
}

pub struct PoolInfo {
    pub address: Address,
    pub token0: Token,
    pub token1: Token,
}

impl Into<f64> for PoolPrice {
    fn into(self) -> f64 {
        let d: f64 = 2_f64.powi(96);
        let sqrt_price = u256_to_f64(self.sqrt_price_x96) / d;
        let raw_price = sqrt_price * sqrt_price;
        let decimal_diff = (self.decimals_0 as i32) - (self.decimals_1 as i32);
        raw_price * 10_f64.powi(decimal_diff)
    }
}
