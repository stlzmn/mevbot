use crate::gecko::GeckoDexes;
use crate::{Client, FeedConfig, FeedError, IndexConfig, Indexer, RawResponse};
use std::sync::Arc;

const PATH: &[&str] = &["networks", "eth", "dexes"];

pub struct GeckoDexIndexer<C: Client> {
    config: FeedConfig,
    client: Arc<C>,
}

impl<C: Client> IndexConfig for GeckoDexIndexer<C> {
    fn config(&self) -> &FeedConfig {
        &self.config
    }
}

impl<C: Client> GeckoDexIndexer<C> {
    pub fn new(config: FeedConfig, client: Arc<C>) -> Self {
        Self { config, client }
    }
}

impl<C: Client> Indexer for GeckoDexIndexer<C> {
    type IndexedData = GeckoDexes;
    async fn fetch(&self) -> Result<RawResponse, FeedError> {
        let mut url = self.config.url().clone();
        url.path_segments_mut().expect("http url").extend(PATH);
        self.client.request(&url).await
    }
}
