use alloy::{
    network::{Ethereum, Network, NetworkTransactionBuilder, TransactionBuilder},
    providers::{Identity, Provider, RootProvider},
};
use eyre::Result;
use std::sync::Arc;

pub async fn _execute<P: Provider<N>, N: Network>(_provider: Arc<P>) -> Result<()> {
    tracing::info!("Executing transaction!!");

    Ok(())
}
