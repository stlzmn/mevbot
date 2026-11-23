use alloy::providers::{ProviderBuilder, WsConnect};
use mev_bot::gecko::GeckoIndexer;
use mev_bot::{AppConfig, Searcher, example_run};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().init();
    let config = AppConfig::load("config/default.toml")?;

    // let ws = WsConnect::new(config.rpc.ws_url);
    // let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);

    // let http_client = Arc::new(HttpClient::default());
    let mut gecko_indexer = GeckoIndexer::new(config.indexer);
    let mut gecko_searcher = Searcher::new(gecko_indexer.subscribe());
    let res = tokio::try_join!(gecko_indexer.build_state(), gecko_searcher.pools());
    println!("{:?}", res);

    Ok(())
}
