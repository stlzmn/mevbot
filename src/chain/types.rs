use alloy::{
    primitives::{Address, U32, aliases::U112},
    signers::k256::elliptic_curve::consts::U11,
};

pub struct PoolTokens(pub Address, pub Address);

pub struct PoolReserves {
    pub reserve0: U112,
    pub reserve1: U11,
    pub block_timestamp: U32,
}
