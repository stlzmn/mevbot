use alloy::{
    network::Network,
    primitives::{U256, keccak256},
    providers::Provider,
    rpc::types::Filter,
    sol,
};
use futures::StreamExt;
use std::sync::Arc;

fn u256_to_f64(price: U256) -> f64 {
    let limbs = price.as_limbs();

    (limbs[0] as f64)
        + (limbs[1] as f64) * 2_f64.powi(64)
        + (limbs[2] as f64) * 2_f64.powi(128)
        + (limbs[3] as f64) * 2_f64.powi(192)
}

pub struct TransactionScanner {
    filter: Filter,
}

impl TransactionScanner {
    pub fn default() -> Self {
        let signature = keccak256("Transfer(address,address,uint256)".as_bytes());
        Self {
            filter: Filter::new().event_signature(signature),
        }
    }

    pub async fn scan<P: Provider<N>, N: Network>(&self, provider: Arc<P>) {
        let Ok(subscription) = provider.subscribe_logs(&self.filter).await else {
            return;
        };
        sol! {
            #[sol(rpc)]
            interface IERC20Metadata {
                function symbol() external view returns (string);
                function decimals() external view returns (uint8);
            }
        }
        let mut stream = subscription.into_stream();
        while let Some(pending) = stream.next().await {
            let hex_a = pending.inner.data.data;
            let token_address = pending.inner.address;
            let contract = IERC20Metadata::new(token_address, &provider);

            if let Some(price) = U256::try_from_be_slice(&hex_a) {
                let Ok(symbol) = contract.symbol().call().await else {
                    continue;
                };
                let Ok(decimals) = contract.decimals().call().await else {
                    continue;
                };
                let price_f64 = u256_to_f64(price) / decimals as f64;
                tracing::info!("[Tx Scanner] : {price_f64} of {} transferred.", symbol);
            }
        }
    }
}
//
// let subscription = provider
//     .subscribe_logs(&Filter::new().event_signature(signature))
//     .await?;
// let mut stream = subscription.into_stream();
