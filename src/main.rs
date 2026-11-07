//TODO:
// config for dex adding
// config for token adding
// price reader
// compoarator of the prices
// execution layer
//
mod consts;
mod pool;
mod price_logger;
mod searcher;
mod slot0;
mod token;

use crate::searcher::Searcher;
use alloy::providers::ProviderBuilder;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let provider = ProviderBuilder::new().connect_http("https://ethereum.publicnode.com".parse()?);

    let searcher = Searcher::from_file("pools.csv");
    let _ = searcher.search(&provider).await;

    Ok(())
}
