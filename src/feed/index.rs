use std::{path::Path, process::Output, time::Duration};

use serde::Serialize;
use url::Url;

use crate::{Client, FeedConfig, FeedError};

pub trait IndexConfig {
    fn config(&self) -> &FeedConfig;
}

fn save<T: Serialize>(what: T, destination: &Path) -> impl Future<Output = Result<(), FeedError>> {
    async move {
        let json = serde_json::to_vec_pretty(&what)?;
        tokio::fs::write(destination, json).await?;
        Ok(())
    }
}

// pub struct GeckoIndexer {}
//
// impl Indexer for GeckoIndexer {
//     fn index(&self) -> impl Future<Output = Result<(), FeedError>> {}
// }

// pub trait IndexingContext
//
// pub trait Indexer<Ctx: IndexingContext>: IndexConfig {
//     type IndexedData: ToString + Serialize;
//     // fn fetch(&self, ctx: &Ctx) -> impl Future<Output = Result<C::Response, FeedError>> {
//     //     async move { ctx.client().request(ctx.url()).await }
//     // }
//     fn index(&self) -> impl Future<Output = Result<(), FeedError>>
//     where
//         Self::IndexedData: TryFrom<C::Response>,
//     {
//         async move {
//             let mut interval =
//                 tokio::time::interval(Duration::from_millis(self.config().interval_ms));
//             loop {
//                 interval.tick().await;
//                 let response: Self::IndexedData = self
//                     .fetch(ctx)
//                     .await?
//                     .try_into()
//                     .map_err(|_| FeedError::DeserializeError)?;
//
//                 saver.save(response, self.config().destination()).await?;
//                 tracing::info!("Reindexed ...");
//             }
//         }
//     }
// }
//
