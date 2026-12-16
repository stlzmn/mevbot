use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::sync::mpsc::Receiver;
use tracing::info;

use crate::Opportunity;

pub async fn execute(opportunities: Arc<Mutex<Receiver<Opportunity>>>) {
    while let Some(opportunity) = opportunities.lock().await.recv().await {
        tracing::info!(
            "[ MEV ] = {:?}, fee_per_gas = {:?}",
            // opportunity.pool0,
            // opportunity.pool1,
            opportunity.mev,
            opportunity.fee,
        );
    }
}
