use crate::Pool;
use alloy::network::Network;
use alloy::providers::Provider;
use std::path::Path;
use std::sync::Arc;

pub struct Searcher {
    pub pools: Vec<Pool>,
}

impl Searcher {
    pub fn from_file(file: impl AsRef<Path>) -> Self {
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

    pub async fn search<P: Provider<N>, N: Network>(&self, _provider: Arc<P>) {
        tracing::info!("Searching for opportunities");
    }
}
