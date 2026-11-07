use crate::token::Token;
use alloy::primitives::Address;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Pool {
    pub address: Address,
    pub token0: Token,
    pub token1: Token,
}
