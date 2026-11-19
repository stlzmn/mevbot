use std::time::Duration;

use serde::Serialize;

use crate::{FeedConfig, FeedError, RawResponse, config, feed};

pub trait IndexConfig {
    fn config(&self) -> &FeedConfig;
}

pub trait Indexer: IndexConfig {
    type IndexedData: ToString + Serialize;
    fn fetch(&self) -> impl Future<Output = Result<RawResponse, FeedError>>;
    fn save(&self, data: Self::IndexedData) -> impl Future<Output = Result<(), FeedError>> {
        async move {
            let json = serde_json::to_vec_pretty(&data)?;
            tokio::fs::write(self.config().destination(), json).await?;
            Ok(())
        }
    }
    fn index(&self) -> impl Future<Output = Result<(), FeedError>>
    where
        Self::IndexedData: TryFrom<feed::client::RawResponse>,
    {
        async move {
            let mut interval =
                tokio::time::interval(Duration::from_millis(self.config().interval_ms));
            loop {
                interval.tick().await;
                let response: Self::IndexedData = self
                    .fetch()
                    .await?
                    .try_into()
                    .map_err(|_| FeedError::DeserializeError)?;
                self.save(response).await?;
                tracing::info!("Reindexed ...");
            }
        }
    }
}
// async fn fetch(&self) -> Result<RawResponse, FeedError> {
//     let mut url = self.config.url().clone();
//     url.path_segments_mut().expect("http url").extend(PATH);
//     self.client.request(&url).await
// }
//
// async fn save(&self, data: Self::IndexedData) -> Result<(), FeedError> {
//     let json = serde_json::to_vec_pretty(&data)?;
//     tokio::fs::write(self.config.dex_dest(), json).await?;
//     Ok(())
// }
//
// async fn index(&self) -> Result<(), FeedError> {
//     let mut interval = tokio::time::interval(Duration::from_millis(self.config.interval_ms()));
//     loop {
//         interval.tick().await;
//         let reponse: Self::IndexedData = self.fetch().await?.try_into()?;
//         self.save(reponse).await?;
//         tracing::info!("Reindexed Gecko Dex list.")
//     }
// }
