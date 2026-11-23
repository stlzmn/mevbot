use alloy::{network::Network, primitives::U256, primitives::Uint, providers::Provider};
use futures::future::join_all;
use std::marker::PhantomData;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::sync::watch::Receiver;

use crate::{AaveWeth, FeedError, PricePair, SwapPairInfo, gecko::PoolRegistry};

pub struct Searcher {
    pub pool_registry: Receiver<PoolRegistry>,
}

impl Searcher {
    pub fn new(pool_registry: Receiver<PoolRegistry>) -> Self {
        Self { pool_registry }
    }

    pub async fn pools(&mut self) -> Result<(), FeedError> {
        // loop {
        let _ = self.pool_registry.changed().await;
        for row in self.pool_registry.borrow().values() {
            println!("{:#?}", row);
        }
        // }
        Ok(())
    }
}

async fn fetch_price_diff<P, N>(provider: &P, swap_info: &SwapPairInfo) -> Result<U256, FeedError>
where
    P: Provider<N>,
    N: Network,
{
    let slot = U256::from(0);
    let price0 = provider
        .get_storage_at(swap_info.pool0().address, slot)
        .await?;
    let price1 = provider
        .get_storage_at(swap_info.pool0().address, slot)
        .await?;

    Ok(price1.wrapping_sub(price0))
}
