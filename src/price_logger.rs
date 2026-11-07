use crate::{slot0::Slot0Storage, token::Token};
use alloy::{
    network::Network,
    primitives::{Address, U256},
    providers::Provider,
};

pub fn u256_to_f64(sqrt_price_x96: U256) -> f64 {
    let limbs = sqrt_price_x96.as_limbs();
    (limbs[0] as f64)
        + (limbs[1] as f64) * 2_f64.powi(64)
        + (limbs[2] as f64) * 2_f64.powi(128)
        + (limbs[3] as f64) * 2_f64.powi(192)
}

pub fn format_price(sqrt_price_x96: U256, d0: u8, d1: u8) -> f64 {
    let d: f64 = 2_f64.powi(96);
    let sqrt_price = u256_to_f64(sqrt_price_x96) / d;
    let raw_price = sqrt_price * sqrt_price;
    let decimal_diff = (d0 as i32) - (d1 as i32);
    raw_price * 10_f64.powi(decimal_diff)
}

pub async fn fetch_ang_log_price<P: Provider<N>, N: Network>(
    p: &P,
    pool_address: Address,
    token0: &Token,
    token1: &Token,
    slot: U256,
) -> eyre::Result<()> {
    let storage = p.get_storage_at(pool_address, slot).await?;
    let storage: Slot0Storage = storage.into();
    let price = format_price(storage.sqrt_price_x96, token0.decimals, token1.decimals);
    tracing::info!(
        "[{}] :: 1 USDC = {} WETH ||| 1 WETH = {} USDC - [POOL: {}]",
        chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
        price,
        1_f64 / price,
        pool_address,
    );
    Ok(())
}
