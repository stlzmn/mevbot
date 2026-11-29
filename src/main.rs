use std::sync::Arc;

use alloy::providers::{ProviderBuilder, WsConnect};
use mev_bot::gecko::GeckoFetcher;
use mev_bot::{AppConfig, PoolIndexer, PoolRegistry, Searcher};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().init();
    let config = AppConfig::load("config/default.toml")?;

    let ws = WsConnect::new(config.rpc.ws_url);
    let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);

    let pool_reg = PoolRegistry::default();

    let mut indexer = PoolIndexer::new(
        provider.clone(),
        GeckoFetcher::new(config.indexer),
        pool_reg.clone(),
    );
    let searcher = Searcher::new(pool_reg.clone(), provider.clone());
    let _ = tokio::join!(indexer.index(), searcher.search());

    Ok(())
}
