use url::Url;

use crate::{FeedConfig, IndexerConfig, StrategyConfig, SwapPairInfo};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub rpc: RpcConfig,
    pub strategy: StrategyConfig,
    pub indexer: IndexerConfig,
}

impl AppConfig {
    pub fn load(path: impl AsRef<Path>) -> eyre::Result<Self> {
        let raw = std::fs::read_to_string(path.as_ref())?;
        let cfg: Self = toml::from_str(&raw)?;
        Ok(cfg)
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct RpcConfig {
    pub ws_url: Url,
    pub request_timeout_ms: u32,
}
impl RpcConfig {
    pub fn new(cfg: RpcConfig) -> Self {
        Self {
            ws_url: cfg.ws_url,
            request_timeout_ms: cfg.request_timeout_ms,
        }
    }
}
