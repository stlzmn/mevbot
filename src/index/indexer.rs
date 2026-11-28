use futures::{StreamExt, pin_mut};

use crate::FeedFetcher;
use std::sync::Arc;

pub struct PoolIndexer<F> {
    source: F,
}

impl<F: FeedFetcher> PoolIndexer<F> {
    pub fn new(source: F) -> Self {
        Self { source }
    }

    pub async fn index(&mut self) {
        let s = self.source.pools();
        pin_mut!(s);
        while let Some(maybe_addr) = s.next().await {
            match maybe_addr {
                Ok(addr) => tracing::info!("Indexing {addr:?}"),
                Err(e) => tracing::error!("{e}"),
            }
        }
    }
}
