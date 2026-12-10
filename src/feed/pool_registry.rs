use async_stream::stream;
use futures::Stream;
use revm::primitives::{Address, address};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::{AddressPair, Pool};

#[derive(Default)]
pub struct Inner {
    pub registry: RwLock<HashMap<AddressPair, Vec<Pool>>>,
}

// use std::{path::Path, process::Output, time::Duration};
//
// use serde::Serialize;
// use url::Url;
//
// use crate::{Client, FeedConfig, FeedError};
//
// fn save<T: Serialize>(what: T, destination: &Path) -> impl Future<Output = Result<(), FeedError>> {
//     async move {
//         let json = serde_json::to_vec_pretty(&what)?;
//         tokio::fs::write(destination, json).await?;
//         Ok(())
//     }
// }

#[derive(Clone, Default)]
pub struct PoolRegistry {
    pub inner: Arc<Inner>,
}

impl PoolRegistry {
    pub async fn get(&self, key: &AddressPair) -> Option<Vec<Pool>> {
        let rw = self.inner.registry.read().await;
        rw.get(key).cloned()
    }

    pub async fn insert(&mut self, key: AddressPair, value: Pool) {
        self.inner
            .registry
            .write()
            .await
            .entry(key)
            .or_insert(vec![])
            .push(value)
    }

    pub async fn snapshot(&self) -> Vec<(AddressPair, Vec<Pool>)> {
        let rw = self.inner.registry.read().await;
        rw.iter()
            .map(|bucket| (bucket.0.to_owned(), bucket.1.to_owned()))
            .collect::<Vec<_>>()
    }
}
