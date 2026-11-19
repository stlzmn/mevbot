use alloy::providers::{ProviderBuilder, WsConnect};
use mev_bot::gecko::{GeckoDexIndexer, GeckoNetworksIndexer, GeckoPoolIndexer};
use mev_bot::{AppConfig, HttpClient, Indexer};
use std::sync::Arc;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let config = AppConfig::load("config/default.toml")?;

    let ws = WsConnect::new(config.rpc.ws_url);
    let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);

    let http_client = Arc::new(HttpClient::default());
    let network_indexer =
        GeckoNetworksIndexer::new(config.indexer.network, Arc::clone(&http_client));
    let dex_indexer = GeckoDexIndexer::new(config.indexer.dexes, Arc::clone(&http_client));
    let pool_indexer = GeckoPoolIndexer::new(config.indexer.pools, Arc::clone(&http_client));
    let _ = tokio::join!(
        network_indexer.index(),
        dex_indexer.index(),
        pool_indexer.index()
    );

    // let searcher: Searcher<_, Ethereum, AaveWeth> =
    //     Searcher::new(Arc::clone(&provider), Arc::clone(&known_swap_pairs));

    Ok(())
}
