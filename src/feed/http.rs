use std::ops::Mul;
use std::time::Duration;

use alloy::rlp::bytes;
use url::Url;

use crate::Client;
use crate::FeedError;

pub struct HttpClient {
    client: reqwest::Client,
}

impl Default for HttpClient {
    fn default() -> Self {
        let client = reqwest::ClientBuilder::new()
            .timeout(Duration::from_secs(1))
            .build()
            .expect("Failed to build HttpClient");
        Self { client }
    }
}

pub struct HttpResponse(pub bytes::Bytes);

impl Client for HttpClient {
    type Response = HttpResponse;
    async fn request(&self, url: Url) -> Result<Self::Response, FeedError> {
        let mut backoff = Duration::from_secs(1);
        let mut max_tries = 10;

        let resp = loop {
            let attempt = self.client.get(url.clone()).send().await?;
            if max_tries == 0 {
                return Err(FeedError::Disconnected);
            }

            match attempt.error_for_status() {
                Ok(resp) => break resp,
                Err(error) if error.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS) => {
                    tracing::info!("Too many requests. Retry in {}", backoff.as_secs_f32());
                    tokio::time::sleep(backoff).await;
                    max_tries -= 1;
                    backoff *= 2;
                }
                Err(_) => {
                    tracing::info!("Unknown http error. Exit.");
                    return Err(FeedError::Disconnected);
                }
            }
        };

        Ok(HttpResponse(resp.bytes().await?))
    }
}
