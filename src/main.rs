use std::sync::Arc;

use alloy::providers::{ProviderBuilder, WsConnect};
use async_stream::stream;
use futures::{StreamExt, pin_mut};
use mev_bot::gecko::GeckoFetcher;
use mev_bot::{AppConfig, FeedFetcher, PoolIndexer, PoolRegistry, Searcher};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().init();
    let config = AppConfig::load("config/default.toml")?;

    // let ws = WsConnect::new(config.rpc.ws_url);
    // let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);
    //
    let pool_reg = PoolRegistry::default();
    let gecko_fetcher = GeckoFetcher::new(config.indexer, pool_reg.clone());
    let mut indexer = PoolIndexer::new(gecko_fetcher);
    // let searcher = Searcher::new(pool_reg.clone(), provider.clone());
    // let _ = tokio::join!(gecko_fetcher.index(), searcher.pools());
    indexer.index().await;

    Ok(())
}
