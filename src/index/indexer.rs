use std::{marker::PhantomData, sync::Arc, time::Duration};

use super::make_pool_key;
use crate::{FeedFetcher, PoolRegistry};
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
    pub fn new(provider: Arc<P>, source: F) -> Self {
        let registry = PoolRegistry::default();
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
                    if let Ok(pool_key) = make_pool_key(self.provider.clone(), addr).await {
                        tracing::info!("Indexing {addr:?}");
                        self.registry.insert(pool_key, addr).await;
                    }
                }
                Err(e) => tracing::error!("{e}"),
            }
            for (k, v) in self.registry.inner.registry.read().await.iter() {
                tracing::info!("Indexed: {k}: {v:#?}");
            }
        }
    }
}
