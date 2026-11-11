use alloy::primitives::Address;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Token {
    pub address: Address,
    pub decimals: u8,
}
