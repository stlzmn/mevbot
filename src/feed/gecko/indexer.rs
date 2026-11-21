use std::{collections::HashMap, time::Duration};

use crate::{
    Client, FeedError, HttpClient, HttpRequest, IndexerConfig,
    gecko::{
        DexId, GeckoDexes, GeckoNetworks, GeckoPools, NetworkId, PoolRegistry, PoolRegistryState,
    },
};

use tokio::sync::watch::Receiver;
use tokio::time::interval;

pub struct GeckoIndexer {
    config: IndexerConfig,
    client: HttpClient,
    pool_registry: PoolRegistry,
}

impl GeckoIndexer {
    pub fn new(config: IndexerConfig) -> Self {
        let client = HttpClient::default();
        let pool_registry = PoolRegistry::default();
        Self {
            config,
            client,
            pool_registry,
        }
    }

    pub fn subscribe(&self) -> Receiver<PoolRegistryState> {
        self.pool_registry.subscribe()
    }

    pub async fn build_state(&mut self) -> Result<(), FeedError> {
        let mut url = self.config.network.url().clone();
        url.set_path("api/v2/networks");
        let mut interval = interval(Duration::from_millis(self.config.network.interval_ms));

        let networks = self
            .client
            .request(HttpRequest(url))
            .await
            .and_then(GeckoNetworks::try_from)?;

        for network in networks {
            let mut url = self.config.network.url().clone();
            url.set_path(format!("api/v2/networks/{}/dexes", network.id).as_str());

            let dexes = self
                .client
                .request(HttpRequest(url))
                .await
                .and_then(GeckoDexes::try_from)?;

            for dex in dexes {
                let mut url = self.config.network.url().clone();
                url.set_path(
                    format!("api/v2/networks/{}/dexes/{}/pools", network.id, dex.id).as_str(),
                );

                interval.tick().await;
                let pools = self
                    .client
                    .request(HttpRequest(url))
                    .await
                    .and_then(GeckoPools::try_from)?;

                let mut registry = HashMap::new();
                for pool in pools {
                    let addrs = registry
                        .entry((NetworkId(network.id.clone()), DexId(dex.id.clone())))
                        .or_insert(Vec::new());
                    addrs.push(pool.attributes.address);
                }
                self.pool_registry.update(registry)?;
                tracing::info!("Waiting 15 secs for next pool batch");
            }
        }
        Ok(())
    }
}
