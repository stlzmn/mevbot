use crate::gecko::dto::GeckoPools;
use crate::{Client, FeedConfig, FeedError, IndexConfig, Indexer, RawResponse};
use std::sync::Arc;

const PATH: &[&str] = &["networks", "eth", "dexes", "uniswap_v3", "pools"];

pub struct GeckoPoolIndexer<C: Client> {
    config: FeedConfig,
    client: Arc<C>,
}

impl<C: Client> GeckoPoolIndexer<C> {
    pub fn new(config: FeedConfig, client: Arc<C>) -> Self {
        Self { config, client }
    }
}

impl<C: Client> IndexConfig for GeckoPoolIndexer<C> {
    fn config(&self) -> &FeedConfig {
        &self.config
    }
}

impl<C: Client> Indexer for GeckoPoolIndexer<C> {
    type IndexedData = GeckoPools;
    async fn fetch(&self) -> Result<RawResponse, FeedError> {
        let mut url = self.config.url().clone();
        url.path_segments_mut().expect("http url").extend(PATH);
        self.client.request(&url).await
    }
}
