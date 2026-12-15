use alloy::{network::Network, providers::Provider};
use revm::primitives::U256;
use tokio::sync::mpsc;

use std::{marker::PhantomData, sync::Arc, time::Duration};

use crate::{AddressPair, ChainState, Pool, PoolPrices, PoolRegistry, Quoter, RevmProvider};

pub struct PoolQuota {
    pool: Pool,
    prices: PoolPrices,
}

pub struct MaybeOpportunity<'a>(pub &'a PoolQuota, pub &'a PoolQuota);

impl<'a> MaybeOpportunity<'a> {
    fn check(&self) -> Option<Opportunity<'a>> {
        let pool0 = self.0;
        let pool1 = self.1;

        let mev = pool0
            .prices
            .zero_for_one
            .abs_diff(pool1.prices.zero_for_one);

        Some(Opportunity {
            pool0: &pool0.pool,
            pool1: &pool1.pool,
            mev,
        })
    }
}

#[derive(Debug)]
pub struct Opportunity<'a> {
    pool0: &'a Pool,
    pool1: &'a Pool,
    mev: U256,
}

pub struct Searcher<P, N> {
    pub pool_registry: PoolRegistry,
    pub provider: Arc<P>,
    pub _n: PhantomData<N>,
}

impl<P, N> Searcher<P, N>
where
    P: Provider<N> + 'static,
    N: Network,
{
    pub fn new(provider: Arc<P>, pool_registry: PoolRegistry, state: ChainState) -> Self {
        let _s = state;
        Self {
            pool_registry,
            provider,
            _n: PhantomData,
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

            for (_token_pair, bucket) in snapshot {
                let (tx, mut rx) = mpsc::channel::<PoolQuota>(50);
                tokio::spawn(async move {
                    let mut bucket = vec![];
                    while let Some(pool_quota) = rx.recv().await {
                        bucket.push(pool_quota);
                    }

                    for p in bucket.windows(2) {
                        if p.len() == 2 {
                            let mopp = MaybeOpportunity(&p[0], &p[1]);
                            if let Some(opportunity) = mopp.check() {
                                tracing::info!(
                                    "Got MEV opportinity between: {:#?} <-> {:#?} ~ [ {:#?} ]",
                                    opportunity.pool0,
                                    opportunity.pool1,
                                    opportunity.mev
                                );
                            }
                        }
                    }
                });

                for pool_info in bucket {
                    if let Some(quoter) = Quoter::from_version(pool_info.swap_kind) {
                        let tx = tx.clone();
                        let provider = self.provider.clone();
                        tokio::spawn(async move {
                            if let Ok(prices) = quoter.price(provider, pool_info.address).await {
                                let info_quota = PoolQuota {
                                    pool: pool_info,
                                    prices,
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
