use std::sync::Arc;

use alloy::node_bindings::Anvil;
use alloy::providers::{Provider, ProviderBuilder, WsConnect};
use mev_bot::gecko::GeckoFetcher;
use mev_bot::{AppConfig, PoolIndexer, PoolRegistry, Searcher, init_chain_state};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().init();
    dotenvy::dotenv().ok();

    let config = AppConfig::load("config/default.toml")?;

    let ws = WsConnect::new(config.rpc.ws_url.clone());
    let provider = ProviderBuilder::new().connect_ws(ws).await?;
    let provider = Arc::new(provider);

    // let fork_block = provider.get_block_number().await?;
    // let anvil = Anvil::new()
    //     .fork(config.rpc.ws_url)
    //     .fork_block_number(fork_block)
    //     .block_time(1u64)
    //     .spawn();
    //
    // let anvil_provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    // let anvil_provider = Arc::new(anvil_provider);

    let pool_reg = PoolRegistry::default();
    let mut indexer = PoolIndexer::new(
        provider.clone(),
        pool_reg.clone(),
        GeckoFetcher::new(config.indexer),
    );
    let chain_state = init_chain_state(provider.clone()).await.unwrap();
    let searcher = Searcher::new(provider.clone(), pool_reg.clone(), chain_state);

    let mut tasks = JoinSet::new();
    tasks.spawn(async move {
        indexer.index().await;
    });
    tasks.spawn(async move {
        searcher.search().await;
    });
    tasks.join_all().await;

    Ok(())
}
