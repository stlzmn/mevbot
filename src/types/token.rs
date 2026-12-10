use alloy::primitives::Address;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct TokenInfo {
    pub symbol: String,
    pub address: Address,
    pub decimals: u8,
}
