use crate::PoolRegistry;
use std::time::Duration;

pub struct Searcher {
    pub pool_registry: PoolRegistry,
}

impl Searcher {
    pub fn new(pool_registry: PoolRegistry) -> Self {
        Self { pool_registry }
    }

    pub async fn pools(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        loop {
            interval.tick().await;
            let pools = self.pool_registry.inner.registry.read().await;
            tracing::info!("Poole to przeszukiwania: {:#?}", pools);
        }
    }
}
