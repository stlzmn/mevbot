use crate::{FeedError, SqliteDb, gecko::PoolRegistry};

#[derive(Debug)]
pub struct GeckoFeedCache {
    pub db: SqliteDb,
}

impl GeckoFeedCache {
    pub fn save(&self, snapshot: PoolRegistry) {
        tracing::info!("Caching {snapshot:#?}");
    }
}
