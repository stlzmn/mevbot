use alloy::rpc::client;
use core::fmt;
use std::str::from_utf8;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::{Client, FeedConfig, FeedError, Indexer, RawResponse, feed::http::HttpClient};

pub struct GeckoNetworksIndexer<C: Client> {
    config: Arc<FeedConfig>,
    client: C,
}

impl<C: Client> GeckoNetworksIndexer<C> {
    pub fn new(config: Arc<FeedConfig>, client: C) -> Self {
        Self { config, client }
    }
}

pub struct GeckoNetworksInfo(String);

impl TryFrom<RawResponse> for GeckoNetworksInfo {
    type Error = FeedError;
    fn try_from(value: RawResponse) -> Result<Self, Self::Error> {
        let parsed = from_utf8(&value.body[..])
            .map_err(|_| FeedError::FeedDataParse)?
            .to_owned();
        Ok(Self(parsed))
    }
}

impl fmt::Display for GeckoNetworksInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<C: Client> Indexer for GeckoNetworksIndexer<C> {
    type IndexedData = GeckoNetworksInfo;
    async fn fetch(&self) -> Result<super::RawResponse, FeedError> {
        self.client.request(self.config.url()).await
    }

    async fn save(&self, data: Self::IndexedData) -> Result<(), FeedError> {
        let mut file =
            File::create(self.config.destination())
                .await
                .map_err(|e| FeedError::OpenFile {
                    path: self.config.destination().to_owned(),
                    source: e,
                })?;
        file.write_all(data.to_string().as_bytes())
            .await
            .map_err(|_| FeedError::IndexSave)
    }

    async fn index(&self) -> Result<(), FeedError> {
        let mut interval = tokio::time::interval(Duration::from_millis(self.config.interval()));
        loop {
            interval.tick().await;
            let reponse: GeckoNetworksInfo = self.fetch().await?.try_into()?;
            self.save(reponse).await?;
        }
    }
}
