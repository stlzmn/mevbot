mod client;
mod config;
mod error;
mod http;
mod index;
mod offchain;
mod onchain;

use alloy::primitives::U256;
pub use client::*;
pub use config::*;
pub use error::*;
pub use http::*;
pub use index::*;
pub use offchain::*;
pub use onchain::*;

#[async_trait::async_trait]
pub trait PriceSource: Send + Sync {
    async fn update(&mut self) -> Result<PriceUpdate, FeedError>;
}

pub struct PriceUpdate {
    pub price: U256,
}
