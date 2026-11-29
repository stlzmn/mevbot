use alloy::network::Network;
use alloy::providers::Provider;
use chrono::RoundingError::DurationExceedsLimit;
use revm::interpreter::GasTracker;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::interval;

use crate::PoolRegistry;
use crate::get_reserves;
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

    pub async fn search(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        let (tx, mut rx) = mpsc::channel(100);

        tokio::spawn(async move {
            while let Some(data) = rx.recv().await {
                if let Ok(slot0) = data {
                    tracing::info!("Slot0 received {slot0:#?}");
                }
            }
        });

        loop {
            let regs: Vec<_> = {
                let guard = self.pool_registry.inner.registry.read().await;
                guard
                    .values()
                    .filter(|bucket| bucket.len() > 2)
                    .cloned()
                    .collect()
            };
            for reg in regs {
                interval.tick().await;
                for address in reg {
                    let p = self.provider.clone();
                    let addr = address.to_owned();
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        let r = slot0_data(p, addr).await;
                        let _ = tx.send(r).await;
                    });
                }
            }
        }
    }
}
