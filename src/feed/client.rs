use alloy::rlp::bytes;
use url::Url;

use crate::FeedError;

pub trait Client {
    fn request(&self, url: &Url) -> impl Future<Output = Result<RawResponse, FeedError>> + Send;
}

pub struct RawResponse {
    pub body: bytes::Bytes,
}
