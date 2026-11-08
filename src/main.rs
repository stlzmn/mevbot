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
mod scanner;
mod searcher;
mod slot0;
mod token;

use crate::searcher::Searcher;
use alloy::providers::{ProviderBuilder, WsConnect};
use scanner::TransactionScanner;
use std::sync::Arc;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let ws = WsConnect::new("wss://ethereum-rpc.publicnode.com");
    let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);

    let provider_scanner = Arc::clone(&provider);
    let provider_searcher = Arc::clone(&provider);
    let scanner = TransactionScanner::default();
    let searcher = Searcher::from_file("pools.csv");

    tokio::join!(
        scanner.scan(provider_scanner),
        searcher.search(provider_searcher)
    );

    Ok(())
}
