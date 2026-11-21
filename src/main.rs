use alloy::providers::{ProviderBuilder, WsConnect};
use mev_bot::AppConfig;
use mev_bot::gecko::GeckoIndexer;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().init();
    let config = AppConfig::load("config/default.toml")?;

    // let ws = WsConnect::new(config.rpc.ws_url);
    // let provider = Arc::new(ProviderBuilder::new().connect_ws(ws).await?);
    //
    // let http_client = Arc::new(HttpClient::default());
    let mut gecko_indexer = GeckoIndexer::new(config.indexer);
    let mut rx = gecko_indexer.subscribe();

    let state_reader = async move {
        loop {
            if rx.changed().await.is_err() {
                tracing::error!("Channel closed (most probably).");
                return;
            }
            println!("{:#?}", *rx.borrow());
        }
    };

    let _ = tokio::join!(gecko_indexer.build_state(), state_reader);

    Ok(())
}
