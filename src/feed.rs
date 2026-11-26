mod client;
mod config;
mod db;
mod error;
pub mod gecko;
mod http;
mod index;
mod pool_registry;
mod price;

use alloy::primitives::U256;
pub use client::*;
pub use config::*;
pub use db::*;
pub use error::*;
pub use http::*;
pub use index::*;
pub use pool_registry::*;
pub use price::*;

#[async_trait::async_trait]
pub trait PriceSource: Send + Sync {
    async fn update(&mut self) -> Result<PriceUpdate, FeedError>;
}

pub struct PriceUpdate {
    pub price: U256,
}
