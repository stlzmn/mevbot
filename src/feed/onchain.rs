use alloy::{network::Network, primitives::U256, providers::Provider};

use crate::{PoolInfo, PoolPrice, Slot0Storage};

pub async fn fetch_price<P: Provider<N>, N: Network>(
    p: &P,
    pool_info: &PoolInfo,
) -> eyre::Result<PoolPrice> {
    let storage: Slot0Storage = p
        .get_storage_at(pool_info.address, U256::from(0))
        .await?
        .into();

    Ok(PoolPrice {
        sqrt_price_x96: storage.sqrt_price_x96,
        decimals_0: pool_info.token0.decimals,
        decimals_1: pool_info.token1.decimals,
    })
}
