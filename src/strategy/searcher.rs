use alloy::network::Network;
use alloy::primitives::Address;
use alloy::providers::Provider;
use tokio::sync::mpsc;

use crate::PoolRegistry;
use crate::Slot0Storage;
use crate::slot0_data;
use crate::u256_to_f64;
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

    pub async fn search(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));

        loop {
            let pool_k_v = self
                .pool_registry
                .inner
                .registry
                .read()
                .await
                .clone()
                .into_iter()
                .filter(|(_, b)| b.len() > 2)
                .collect::<Vec<(String, Vec<Address>)>>();

            for (pool_id, bucket) in pool_k_v {
                interval.tick().await;
                let (tx, mut rx) = mpsc::channel::<Slot0Storage>(50);

                tokio::spawn(async move {
                    let mut prices = Vec::new();
                    while let Some(data) = rx.recv().await {
                        prices.push(data.sqrt_price_x96);
                    }
                    tracing::info!("{}\t{:#?}", pool_id, prices);
                });

                for address in bucket {
                    let p = self.provider.clone();
                    let addr = address.to_owned();
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        if let Ok(r) = slot0_data(p, addr).await {
                            let _ = tx.send(r).await;
                        }
                    });
                }
            }
        }
    }
}
