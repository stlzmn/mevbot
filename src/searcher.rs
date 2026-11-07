use crate::pool::Pool;
use crate::price_logger::fetch_ang_log_price;
use alloy::network::Network;
use alloy::primitives::U256;
use alloy::providers::Provider;
use std::time::Duration;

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
        for raw_pool in rdr.deserialize() {
            if let Ok(pool) = raw_pool {
                pools.push(pool);
            };
        }

        Self { pools }
    }

    pub async fn search<P: Provider<N>, N: Network>(&self, provider: &P) {
        for pool in self.pools.iter().cycle() {
            match fetch_ang_log_price(
                provider,
                pool.address,
                &pool.token0,
                &pool.token1,
                U256::from(0),
            )
            .await
            {
                Ok(_) => {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
                Err(e) => {
                    tracing::error!("Failed to fetch price due to: {e}. Retrying in 2 secs");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            }
        }
    }
}
