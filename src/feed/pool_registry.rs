use alloy::primitives::Address;
use async_stream::stream;
use futures::Stream;
use std::collections::HashMap;
use std::collections::hash_map::Values;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct Inner {
    pub registry: RwLock<HashMap<String, Vec<Address>>>,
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
    pub async fn get(&self, key: &str) -> Option<Vec<Address>> {
        self.inner
            .registry
            .read()
            .await
            .get(key)
            .map(|x| x.to_owned())
    }

    pub async fn insert(&mut self, key: String, value: Address) {
        self.inner
            .registry
            .write()
            .await
            .entry(key)
            .or_insert(vec![])
            .push(value)
    }

    // pub async fn stream(&mut self) -> impl Stream<Item = (&String, &Vec<Address>)> {
    //     let inner = self.inner.clone();
    //     stream! {
    //         for bucket in inner.registry.read().await.iter() {
    //             yield bucket;
    //         }
    //     }
    // }
}
