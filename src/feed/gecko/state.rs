use alloy::primitives::Address;
use std::collections::HashMap;
use tokio::sync::watch::{self, Receiver, Sender};

use crate::FeedError;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct NetworkId(pub String);

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct DexId(pub String);

pub type PoolRegistryState = HashMap<(NetworkId, DexId), Vec<Address>>;

#[derive(Debug)]
pub struct PoolRegistry {
    tx: Sender<PoolRegistryState>,
    _rx: Receiver<PoolRegistryState>,
}

impl Default for PoolRegistry {
    fn default() -> Self {
        let (tx, _rx) = watch::channel(HashMap::new());
        Self { tx, _rx }
    }
}

impl PoolRegistry {
    pub fn subscribe(&self) -> Receiver<PoolRegistryState> {
        self.tx.subscribe()
    }

    pub fn update(&mut self, value: PoolRegistryState) -> Result<(), FeedError> {
        if let Err(e) = self.tx.send(value) {
            println!("{e}");
        }
        Ok(())
    }
}
