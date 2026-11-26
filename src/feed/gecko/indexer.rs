use crate::{
    Client, FeedError, HttpClient, HttpResponse, IndexerConfig, Pool,
    gecko::{GeckoDexes, GeckoNetworks, GeckoPools},
};
use std::sync::Arc;
use std::{collections::HashMap, time::Duration};

use alloy::primitives::Address;
use futures::sink::Feed;
use serde::{Deserialize, de::DeserializeOwned};
use tokio::sync::RwLock;
use tokio::time::interval;
use url::Url;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct NetworkId(String);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct DexId(String);

pub type PoolRegistry = HashMap<String, Vec<Address>>;

pub struct GeckoIndexer {
    config: IndexerConfig,
    client: HttpClient,
    pool_reg: Arc<RwLock<PoolRegistry>>,
}

impl GeckoIndexer {
    pub fn new(config: IndexerConfig) -> Self {
        let client = HttpClient::default();
        let pool_reg = Arc::new(RwLock::new(HashMap::new()));

        Self {
            config,
            client,
            pool_reg,
        }
    }

    async fn fetch<
        T: DeserializeOwned + TryFrom<HttpResponse, Error = FeedError> + IntoIterator,
    >(
        &mut self,
        path: &[&str],
    ) -> Result<T, FeedError> {
        let mut url = self.config.network.url().clone();
        url.path_segments_mut()
            .map_err(|_| FeedError::DeserializeError)?
            .extend(path);
        self.client.request(url).await.and_then(T::try_from)
    }

    pub async fn index(&mut self) -> Result<(), FeedError> {
        let networks = self.fetch::<GeckoNetworks>(&["networks"]).await?;
        for network in networks {
            let dexes = self
                .fetch::<GeckoDexes>(&["networks", network.id.as_str(), "dexes"])
                .await?;
            for dex in dexes {
                let pools = self
                    .fetch::<GeckoPools>(&[
                        "networks",
                        network.id.as_str(),
                        "dexes",
                        dex.id.as_str(),
                        "pools",
                    ])
                    .await?;
                for pool in pools {
                    tracing::info!("{pool:#?}");
                }
            }
        }

        Ok(())

        // for network in networks {
        //     let mut url = self.config.network.url().clone();
        //     url.set_path(format!("api/v2/networks/{}/dexes", network.id).as_str());
        //
        //     let Ok(dexes) = self
        //         .client
        //         .request(url)
        //         .await
        //         .and_then(GeckoDexes::try_from)
        //     else {
        //         tracing::info!("Shitty dex value, continue;");
        //         continue;
        //     };
        //
        //     for dex in dexes {
        //         let mut url = self.config.network.url().clone();
        //         url.set_path(
        //             format!("api/v2/networks/{}/dexes/{}/pools", network.id, dex.id).as_str(),
        //         );
        //
        //         interval.tick().await;
        //         let Ok(pools) = self
        //             .client
        //             .request(url)
        //             .await
        //             .and_then(GeckoPools::try_from)
        //         else {
        //             tracing::info!("Shitty pool value, continue;");
        //             continue;
        //         };
        //
        //         for pool in pools {
        //             self.tx.send_modify(|state| {
        //                 let t0 = pool.attributes.relationships.base_token.data.id;
        //                 let t1 = pool.attributes.relationships.quote_token.data.id;
        //                 if let Some(pair_token) = super::utils::pair_addrs(&t0, &t1) {
        //                     let addresses = state.entry(pair_token).or_insert(Vec::new());
        //                     addresses.push(pool.attributes.address);
        //                 } else {
        //                     tracing::info!("Failed to create pool key");
        //                 }
        //             });
        //         }
        //         tracing::info!("Waiting 15 secs for next pool batch");
        //     }
        // }
    }
}
