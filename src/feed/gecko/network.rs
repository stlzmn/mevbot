use std::time::Duration;

use crate::gecko::dto::GeckoNetworks;
use crate::{Client, FeedConfig, FeedError, IndexConfig, Indexer, RawResponse};

const PATH: &str = "networks";

pub struct GeckoNetworksIndexer<C: Client> {
    config: FeedConfig,
    client: C,
}

impl<C: Client> GeckoNetworksIndexer<C> {
    pub fn new(config: FeedConfig, client: C) -> Self {
        Self { config, client }
    }
}

impl<C: Client> IndexConfig for GeckoNetworksIndexer<C> {
    fn config(&self) -> &FeedConfig {
        &self.config
    }
}

impl<C: Client> Indexer for GeckoNetworksIndexer<C> {
    type IndexedData = GeckoNetworks;
    async fn fetch(&self) -> Result<RawResponse, FeedError> {
        let mut url = self.config.url().clone();
        url.path_segments_mut().expect("http url").extend([PATH]);
        self.client.request(&url).await
    }
}
