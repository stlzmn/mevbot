use alloy::{network::Network, primitives::U256, primitives::Uint, providers::Provider};
use futures::future::join_all;
use std::marker::PhantomData;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::{AaveWeth, FeedError, PricePair, SwapPairInfo};

pub struct Searcher<P, N, Pair> {
    provider: Arc<P>,
    swaps: Arc<RwLock<Vec<SwapPairInfo>>>,
    _n: PhantomData<(N, Pair)>,
}

impl<P, N, Pair> Searcher<P, N, Pair> {
    pub fn new(provider: Arc<P>, swaps: Arc<RwLock<Vec<SwapPairInfo>>>) -> Self {
        Self {
            provider,
            swaps,
            _n: PhantomData,
        }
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

impl<P, N, Pair> Searcher<P, N, Pair>
where
    P: Provider<N>,
    N: Network,
    Pair: PricePair,
{
    pub async fn run(&mut self) -> Result<(), FeedError> {
        let swaps_snap = self.swaps.read().await;
        let tasks = swaps_snap
            .iter()
            .map(|pair| fetch_price_diff(&self.provider, pair));
        let res = join_all(tasks).await;
        tracing::info!(diff = ?res);

        Ok(())
    }
}
