use alloy::network::Network;
use alloy::providers::Provider;
use tokio::task::JoinSet;

use crate::PoolRegistry;
use crate::slot0_data;
use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

pub struct Searcher<P, N> {
    pub pool_registry: PoolRegistry,
    pub provider: Arc<P>,
    _n: PhantomData<N>,
}

impl<P, N> Searcher<P, N>
where
    P: Provider<N> + 'static,
    N: Network,
{
    pub fn new(pool_registry: PoolRegistry, provider: Arc<P>) -> Self {
        Self {
            pool_registry,
            provider,
            _n: PhantomData,
        }
    }

    pub async fn pools(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        loop {
            interval.tick().await;
            let pools = self.pool_registry.inner.registry.read().await;
            for (_pool_id, addresses) in pools.iter() {
                let mut set = JoinSet::new();
                for address in addresses {
                    let p = self.provider.clone();
                    let addr = address.to_owned();
                    set.spawn(async move { slot0_data(p, addr).await });
                }
                while let Some(slot) = set.join_next().await {
                    let data = slot.unwrap().unwrap();
                    tracing::info!("{addresses:?} -> {:#?}", data);
                }
            }
        }
    }
}
