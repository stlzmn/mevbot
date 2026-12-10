use std::{marker::PhantomData, sync::Arc};

use crate::{FeedFetcher, PoolRegistry, get_pool_info, index::utils::pair_addrs};
use alloy::{network::Network, providers::Provider};
use futures::{StreamExt, pin_mut};

pub struct PoolIndexer<P, N, F> {
    provider: Arc<P>,
    source: F,
    registry: PoolRegistry,
    _n: PhantomData<N>,
}

impl<P, N, F> PoolIndexer<P, N, F>
where
    P: Provider<N>,
    N: Network,
    F: FeedFetcher,
{
    pub fn new(provider: Arc<P>, registry: PoolRegistry, source: F) -> Self {
        Self {
            provider,
            source,
            registry,
            _n: PhantomData,
        }
    }

    pub async fn index(&mut self) {
        let s = self.source.pools();
        pin_mut!(s);

        while let Some(maybe_addr) = s.next().await {
            match maybe_addr {
                Ok(addr) => {
                    if let Ok(pool) = get_pool_info(self.provider.clone(), addr).await {
                        if let Some(key) = pair_addrs(pool.token0.address, pool.token1.address) {
                            tracing::info!("Indexing {key}");
                            self.registry.insert(key, pool).await;
                        }
                    }
                }
                Err(e) => tracing::error!("{e}"),
            }
        }
    }
}
