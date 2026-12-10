use alloy::primitives::Address;
use tokio::sync::mpsc;

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use crate::{AddressPair, ChainState, Pool, PoolRegistry, Quota, Quoter, RevmProvider};

pub struct Searcher {
    pub pool_registry: PoolRegistry,
    pub quoter: Arc<Mutex<Quoter>>,
}

impl Searcher {
    pub fn new(provider: RevmProvider, pool_registry: PoolRegistry, state: ChainState) -> Self {
        Self {
            pool_registry,
            quoter: Arc::new(Mutex::new(Quoter::new(provider, state))),
        }
    }

    pub async fn search(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));

        loop {
            interval.tick().await;
            let snapshot: Vec<(AddressPair, Vec<Pool>)> = self
                .pool_registry
                .snapshot()
                .await
                .into_iter()
                .filter(|(_, b)| b.len() > 1)
                .collect::<Vec<_>>();

            for (token_pair, bucket) in snapshot {
                let (tx, mut rx) = mpsc::channel::<(Pool, Quota)>(50);
                tokio::spawn(async move {
                    let mut prices = Vec::new();
                    while let Some(res) = rx.recv().await {
                        prices.push(res);
                    }
                    tracing::info!("{}\t{:#?}", token_pair, prices);
                });

                for pool_info in bucket {
                    let tx = tx.clone();
                    let quoter = self.quoter.clone();
                    tokio::spawn(async move {
                        if let Ok(quota) = quoter.lock().await.quote(
                            pool_info.address,
                            pool_info.token0.address,
                            pool_info.token1.address,
                            Default::default(),
                        ) {
                            let _ = tx.send((pool_info, quota)).await;
                        } else {
                            tracing::info!("Quota calc failed");
                        }
                    });
                }
            }
        }
    }
}
