mod client;
mod config;
mod db;
mod error;
pub mod gecko;
mod http;
mod pool_registry;
mod price;

use alloy::primitives::{Address, U256};
pub use client::*;
pub use config::*;
pub use db::*;
pub use error::*;
use futures::Stream;
pub use http::*;
pub use pool_registry::*;
pub use price::*;
use serde::de::DeserializeOwned;

#[async_trait::async_trait]
pub trait PriceSource: Send + Sync {
    async fn update(&mut self) -> Result<PriceUpdate, FeedError>;
}

pub struct PriceUpdate {
    pub price: U256,
}

pub trait FeedFetcher {
    fn fetch<T: DeserializeOwned + TryFrom<HttpResponse, Error = FeedError> + IntoIterator>(
        &mut self,
        path: &[&str],
    ) -> impl Future<Output = Result<T, FeedError>>;
    fn pools(&mut self) -> impl Stream<Item = Result<Address, FeedError>>;
}
