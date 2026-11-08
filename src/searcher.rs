use crate::pool::Pool;
use crate::price_logger::fetch_price;
use alloy::network::Network;
use alloy::primitives::U256;
use alloy::providers::Provider;
use std::sync::Arc;

pub struct Searcher {
    pub pools: Vec<Pool>,
}

impl Searcher {
    pub fn from_file(file: &str) -> Self {
        let file = std::fs::File::open(file).expect("File not found.");
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(file);

        let mut pools = vec![];
        for pool in rdr.deserialize().flatten() {
            pools.push(pool);
        }

        Self { pools }
    }

    pub async fn search<P: Provider<N>, N: Network>(&self, provider: Arc<P>) {
        // loop {
        let t = self.pools.iter().map(|p| {
            fetch_price(
                provider.clone(),
                p.address,
                &p.token0,
                &p.token1,
                U256::from(0),
            )
        });
        let res = futures::future::join_all(t).await;
        for price in res.into_iter().flatten() {
            tracing::info!(
                "[MEV Searcher] : [{}] :: 1 USDC = {} WETH ||| 1 WETH = {} USDC ",
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
                price,
                1_f64 / price,
            );
        }
        // }
    }
}
