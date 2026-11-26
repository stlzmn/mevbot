use alloy::primitives::Address;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct Inner {
    pub registry: RwLock<HashMap<String, Vec<Address>>>,
}

#[derive(Clone, Default)]
pub struct PoolRegistry {
    pub inner: Arc<Inner>,
}

impl PoolRegistry {
    pub async fn get(&self, key: &str) -> Option<Vec<Address>> {
        self.inner
            .registry
            .read()
            .await
            .get(key)
            .map(|x| x.to_owned())
    }

    pub async fn insert(&mut self, key: String, value: Address) {
        self.inner
            .registry
            .write()
            .await
            .entry(key)
            .or_insert(vec![])
            .push(value)
    }
}
