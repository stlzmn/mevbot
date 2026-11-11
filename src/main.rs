use alloy::providers::{ProviderBuilder, WsConnect};
use mev_bot::{Config, GeckoNetworksIndexer, HttpClient, Indexer, Searcher, TransactionScanner};
use std::sync::Arc;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let config = Arc::new(Config::load("config/default.toml")?);

    let ws = WsConnect::new(config.rpc.ws_url.clone());
    let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);

    let scanner = TransactionScanner::default();
    let searcher = Searcher::from_file(config.pools.dest.clone());

    let feed_cfg = Arc::new(config.feed.clone());
    let gecko_indexer = GeckoNetworksIndexer::new(feed_cfg, HttpClient::default());

    tokio::spawn(async move {
        gecko_indexer.index().await.expect("Indexer sie zjebal");
    });
    tokio::join!(
        scanner.scan(Arc::clone(&provider)),
        searcher.search(Arc::clone(&provider))
    );

    Ok(())
}
