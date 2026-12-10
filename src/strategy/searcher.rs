use alloy::primitives::Address;
use tokio::sync::mpsc;

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use crate::{AddressPair, ChainState, PoolRegistry, Quoter, RevmProvider, get_token_addr_pair};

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
            let pool_k_v = self
                .pool_registry
                .inner
                .registry
                .read()
                .await
                .clone()
                .into_iter()
                .filter(|(_, b)| b.len() > 2)
                .collect::<Vec<(AddressPair, Vec<Address>)>>();

            for (pool_id, bucket) in pool_k_v {
                interval.tick().await;
                let (tx, mut rx) = mpsc::channel::<(Address, AddressPair)>(50);

                let quoter = self.quoter.clone();
                tokio::spawn(async move {
                    let mut prices = Vec::new();
                    while let Some((pool, data)) = rx.recv().await {
                        prices.push(quoter.lock().await.quote(
                            pool,
                            data.0,
                            data.1,
                            Default::default(),
                        ));
                    }
                    tracing::info!("{}\t{:#?}", pool_id, prices);
                });

                for address in bucket {
                    let quoter = self.quoter.clone();
                    let pool = address.to_owned();
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        if let Ok(pair) =
                            get_token_addr_pair(quoter.lock().await.provider.clone(), address).await
                        {
                            let _ = tx.send((pool, pair)).await;
                        }
                    });
                }
            }
        }
    }
}
