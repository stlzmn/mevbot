use crate::{
    Client, FeedError, GeckoFeedCache, HttpClient, HttpRequest, IndexerConfig, SqliteDb,
    gecko::{GeckoDexes, GeckoNetworks, GeckoPools},
};
use std::sync::Arc;
use std::{collections::HashMap, time::Duration};
use tokio::task;

use alloy::primitives::Address;
use tokio::sync::watch::{self, Receiver, Sender};
use tokio::time::interval;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct NetworkId(String);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct DexId(String);

pub type PoolRegistry = HashMap<String, Vec<Address>>;

pub struct GeckoIndexer {
    config: IndexerConfig,
    client: HttpClient,
    tx: Sender<PoolRegistry>,
    _rx: Receiver<PoolRegistry>,
    cache: GeckoFeedCache,
}

impl GeckoIndexer {
    pub fn new(config: IndexerConfig) -> Self {
        let client = HttpClient::default();
        let pool_registry = HashMap::new();
        let (tx, _rx) = watch::channel(pool_registry);
        let cache = GeckoFeedCache {
            db: SqliteDb::default(),
        };
        Self {
            config,
            client,
            tx,
            _rx,
            cache,
        }
    }

    pub fn subscribe(&self) -> Receiver<PoolRegistry> {
        self.tx.subscribe()
    }

    pub async fn caching_task(&self) {
        let (tx, mut rx) = tokio::sync::mpsc::channel(10);
        while let Some(snapshot) = rx.recv().await {
            self.cache.save(snapshot);
        }

        let mut interval = interval(Duration::from_secs(10));

        let rx = self.tx.subscribe();
        tokio::spawn(async move {
            loop {
                interval.tick().await;
                let x = rx.borrow().clone();
                let _ = tx.send(x).await;
            }
        });
    }

    pub async fn build_state(&mut self) -> Result<(), FeedError> {
        let mut url = self.config.network.url().clone();
        url.set_path("api/v2/networks");
        let mut interval = interval(Duration::from_millis(self.config.network.interval_ms));

        // self.caching_task().await;

        let networks = self
            .client
            .request(HttpRequest(url))
            .await
            .and_then(GeckoNetworks::try_from)?;

        for network in networks {
            let mut url = self.config.network.url().clone();
            url.set_path(format!("api/v2/networks/{}/dexes", network.id).as_str());

            let Ok(dexes) = self
                .client
                .request(HttpRequest(url))
                .await
                .and_then(GeckoDexes::try_from)
            else {
                tracing::info!("Shitty dex value, continue;");
                continue;
            };

            for dex in dexes {
                let mut url = self.config.network.url().clone();
                url.set_path(
                    format!("api/v2/networks/{}/dexes/{}/pools", network.id, dex.id).as_str(),
                );

                println!("{dex:#?}");

                interval.tick().await;
                let Ok(pools) = self
                    .client
                    .request(HttpRequest(url))
                    .await
                    .and_then(GeckoPools::try_from)
                else {
                    tracing::info!("Shitty pool value, continue;");
                    continue;
                };

                for pool in pools {
                    tracing::info!("{pool:#?}");
                    // self.tx.send_modify(|state| {
                    //     let t0 = pool.attributes.relationships.base_token.data.id;
                    //     let t1 = pool.attributes.relationships.quote_token.data.id;
                    //     if let Some(pair_token) = super::utils::pair_addrs(&t0, &t1) {
                    //         let addresses = state.entry(pair_token).or_insert(Vec::new());
                    //         addresses.push(pool.attributes.address);
                    //     } else {
                    //         tracing::info!("Failed to create pool key");
                    //     }
                    // });
                }
                tracing::info!("Waiting 15 secs for next pool batch");
            }
        }
        Ok(())
    }
}
