use url::Url;

use crate::FeedError;
use crate::{Client, RawResponse};

pub struct HttpClient {
    client: reqwest::Client,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

impl Client for HttpClient {
    async fn request(&self, url: &Url) -> Result<RawResponse, FeedError> {
        let resp = self
            .client
            .get(url.clone())
            .send()
            .await?
            .error_for_status()?;
        let body = resp.bytes().await?;

        Ok(RawResponse { body })
    }
}
