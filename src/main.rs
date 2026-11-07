//TODO:
// config for dex adding
// config for token adding
// price reader
// compoarator of the prices
// execution layer
//
mod consts;
mod price_logger;
mod slot0;
mod token;

use std::time::Duration;

use crate::price_logger::fetch_ang_log_price;
use alloy::{
    primitives::{Address, U256, address},
    providers::{Provider, ProviderBuilder},
};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let provider = ProviderBuilder::new().connect_http("https://ethereum.publicnode.com".parse()?);
    let usdc_weth_pool = address!("0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640");

    loop {
        match fetch_ang_log_price(&provider, usdc_weth_pool, U256::from(0)).await {
            Ok(_) => {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(e) => {
                tracing::error!("Failed to fetch price due to: {e}. Retrying in 2 secs");
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}
