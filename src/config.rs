use url::Url;

use crate::{FeedConfig, StrategyConfig};
use std::path::{Path, PathBuf};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub rpc: RpcConfig,
    pub strategy: StrategyConfig,
    pub feed: FeedConfig,
    pub pools: PoolsConfig,
}

impl Config {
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

#[derive(Debug, serde::Deserialize)]
pub struct PoolsConfig {
    pub dest: PathBuf,
}
