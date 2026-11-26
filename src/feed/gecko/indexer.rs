use crate::{
    Client, FeedError, HttpClient, HttpResponse, IndexerConfig, Pool, PoolRegistry,
    gecko::{GeckoDexes, GeckoNetworks, GeckoPools},
};
use std::{collections::HashMap, time::Duration};

use alloy::primitives::Address;
use serde::{Deserialize, de::DeserializeOwned};

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct NetworkId(String);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct DexId(String);

pub struct GeckoIndexer {
    config: IndexerConfig,
    client: HttpClient,
    pool_reg: PoolRegistry,
}

impl GeckoIndexer {
    pub fn new(config: IndexerConfig, pool_reg: PoolRegistry) -> Self {
        let client = HttpClient::default();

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
                    let dex_id = dex.id.clone();
                    tracing::info!("Saving pool from {:?}", dex_id);
                    self.pool_reg.insert(dex_id, pool.attributes.address).await;
                }
            }
        }

        Ok(())
    }
}
