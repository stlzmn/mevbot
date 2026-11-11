use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use url::Url;

#[derive(Debug, serde::Deserialize, Clone)]
pub struct FeedConfig {
    url: Url,
    dest: PathBuf,
    interval_ms: u64,
}

impl FeedConfig {
    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn destination(&self) -> &Path {
        &self.dest
    }

    pub fn interval(&self) -> u64 {
        self.interval_ms
    }
}
