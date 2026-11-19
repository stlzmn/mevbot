use std::path::{Path, PathBuf};

use alloy::primitives::Address;
use serde::Deserialize;
use url::Url;

#[derive(Debug, serde::Deserialize, Clone)]
pub struct IndexerConfig {
    pub network: FeedConfig,
    pub dexes: FeedConfig,
    pub pools: FeedConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct FeedConfig {
    pub url: Url,
    pub destination: PathBuf,
    pub interval_ms: u64,
}

impl FeedConfig {
    pub fn new(cfg: FeedConfig) -> Self {
        Self {
            url: cfg.url,
            destination: cfg.destination,
            interval_ms: cfg.interval_ms,
        }
    }
    pub fn interval_ms(&self) -> u64 {
        self.interval_ms
    }
    pub fn url(&self) -> &Url {
        &self.url
    }
    pub fn destination(&self) -> &Path {
        &self.destination
    }
}

#[derive(Debug, Deserialize, Clone)]
#[serde(transparent)]
pub struct SwapPairInfo {
    pub swaps: [PoolInfo; 2],
}

impl SwapPairInfo {
    pub fn pool0(&self) -> &PoolInfo {
        &self.swaps[0]
    }

    pub fn pool1(&self) -> &PoolInfo {
        &self.swaps[1]
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct PoolInfo {
    pub name: String,
    pub address: Address,
    pub token0: Address,
    pub decimals0: u8,
    pub token1: Address,
    pub decimals1: u8,
}
