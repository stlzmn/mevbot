use crate::{TokenInfo, u256_to_f64};
use alloy::primitives::{Address, U256};
use serde::Deserialize;

#[derive(Clone, PartialEq, Eq, Deserialize, Debug)]
pub struct Pool {
    pub symbol: String,
    pub address: Address,
    pub token0: TokenInfo,
    pub token1: TokenInfo,
    pub swap_kind: u8,
}

// pub struct PoolPrice {
//     pub sqrt_price_x96: U256,
//     pub decimals_0: u8,
//     pub decimals_1: u8,
// }
//
// impl From<PoolPrice> for f64 {
//     fn from(item: PoolPrice) -> f64 {
//         let d: f64 = 2_f64.powi(96);
//         let sqrt_price = u256_to_f64(item.sqrt_price_x96) / d;
//         let raw_price = sqrt_price * sqrt_price;
//         let decimal_diff = (item.decimals_0 as i32) - (item.decimals_1 as i32);
//         raw_price * 10_f64.powi(decimal_diff)
//     }
// }

#[derive(Debug, Clone, Copy)]
pub struct PoolPrice(pub Option<U256>);
