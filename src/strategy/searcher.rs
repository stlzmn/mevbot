use alloy::{network::Network, providers::Provider};
use revm::primitives::U256;
use std::{marker::PhantomData, sync::Arc, time::Duration};
use tokio::sync::Mutex;
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::{AddressPair, ChainState, Pool, PoolPrice, PoolRegistry, Quoter, estimate_fee};

#[derive(Clone)]
pub struct PoolQuota {
    pool: Pool,
    price: PoolPrice,
    fee: U256,
}

#[derive(Clone)]
pub struct MaybeOpportunity(pub PoolQuota, pub PoolQuota);

impl MaybeOpportunity {
    fn check(&self, fee: U256) -> Option<Opportunity> {
        let pool0 = self.0.clone();
        let pool1 = self.1.clone();

        // let mev = pool0.price.0.abs_diff(pool1.prices.zero_for_one);
        let value = pool0
            .price
            .0
            .unwrap_or(U256::ZERO)
            .abs_diff(pool1.price.0.unwrap_or(U256::ZERO));

        Some(Opportunity {
            pool0: pool0.pool.clone(),
            pool1: pool1.pool.clone(),
            mev: value,
            fee,
        })
    }
}

#[derive(Debug)]
pub struct Opportunity {
    pub pool0: Pool,
    pub pool1: Pool,
    pub mev: U256,
    pub fee: U256,
}

pub struct Searcher<P, N> {
    pub pool_registry: PoolRegistry,
    pub provider: Arc<P>,
    pub tx: Sender<Opportunity>,
    pub rx: Arc<Mutex<Receiver<Opportunity>>>,
    pub _n: PhantomData<N>,
}

impl<P, N> Searcher<P, N>
where
    P: Provider<N> + 'static,
    N: Network,
{
    pub fn new(provider: Arc<P>, pool_registry: PoolRegistry, state: ChainState) -> Self {
        let (tx, rx) = mpsc::channel(100);
        let _s = state;
        Self {
            pool_registry,
            provider,
            tx,
            rx: Arc::new(Mutex::new(rx)),
            _n: PhantomData,
        }
    }

    pub fn subscribe(&self) -> Arc<Mutex<Receiver<Opportunity>>> {
        self.rx.clone()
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

            for (_token_pair, bucket) in snapshot {
                let (tx, mut rx) = mpsc::channel::<PoolQuota>(50);
                let outbound = self.tx.clone();
                tokio::spawn(async move {
                    let mut bucket = vec![];
                    while let Some(pool_quota) = rx.recv().await {
                        bucket.push(pool_quota);
                    }

                    for p in bucket.windows(2) {
                        if p.len() == 2 {
                            let mopp = MaybeOpportunity(p[0].clone(), p[1].clone());
                            if let Some(opportunity) = mopp.check(p[0].fee)
                                && let Err(e) = outbound.send(opportunity).await
                            {
                                tracing::info!("Failed to send opportunity, {e}");
                            }
                        }
                    }
                });

                for pool_info in bucket {
                    if let Some(quoter) = Quoter::from_version(pool_info.swap_kind) {
                        let tx = tx.clone();
                        let provider = self.provider.clone();
                        tokio::spawn(async move {
                            if let Ok(price) =
                                quoter.price(provider.clone(), pool_info.address).await
                            {
                                let fee = estimate_fee(provider).await.unwrap_or(U256::ZERO);
                                let info_quota = PoolQuota {
                                    pool: pool_info,
                                    price,
                                    fee,
                                };
                                let _ = tx.send(info_quota).await;
                            }
                        });
                    }
                }
            }
        }
    }
}
