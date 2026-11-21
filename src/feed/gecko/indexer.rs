use std::{collections::HashMap, time::Duration};

use crate::{
    Client, FeedError, HttpClient, HttpRequest, IndexerConfig,
    gecko::{GeckoDexes, GeckoNetworks, GeckoPools},
};

use alloy::primitives::Address;
use tokio::sync::watch::{self, Receiver, Sender};
use tokio::time::interval;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct NetworkId(String);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct DexId(String);

pub type PoolRegistryKey = (NetworkId, DexId);
pub type PoolRegistry = HashMap<PoolRegistryKey, Vec<Address>>;

pub struct GeckoIndexer {
    config: IndexerConfig,
    client: HttpClient,
    tx: Sender<PoolRegistry>,
    rx: Receiver<PoolRegistry>,
}

impl GeckoIndexer {
    pub fn new(config: IndexerConfig) -> Self {
        let client = HttpClient::default();
        let pool_registry = HashMap::new();
        let (tx, rx) = watch::channel(pool_registry);
        Self {
            config,
            client,
            tx,
            rx,
        }
    }

    pub fn subscribe(&self) -> Receiver<PoolRegistry> {
        self.tx.subscribe()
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

                for pool in pools {
                    self.tx.send_modify(|state| {
                        let addrs = state
                            .entry((NetworkId(network.id.clone()), DexId(dex.id.clone())))
                            .or_insert(Vec::new());
                        addrs.push(pool.attributes.address);
                    });
                }
                tracing::info!("Waiting 15 secs for next pool batch");
            }
        }
        Ok(())
    }
}
