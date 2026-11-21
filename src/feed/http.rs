use alloy::rlp::bytes;
use url::Url;

use crate::Client;
use crate::FeedError;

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

pub struct HttpResponse(pub bytes::Bytes);
pub struct HttpRequest(pub Url);

impl Client for HttpClient {
    type Request = HttpRequest;
    type Response = HttpResponse;
    async fn request(&self, request: HttpRequest) -> Result<Self::Response, FeedError> {
        let resp = self
            .client
            .get(request.0)
            .send()
            .await?
            .error_for_status()?;
        let body = resp.bytes().await?;

        Ok(HttpResponse(body))
    }
}
