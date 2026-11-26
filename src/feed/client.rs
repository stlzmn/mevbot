use url::Url;

use crate::FeedError;

pub trait Client {
    type Response;
    fn request(&self, url: Url) -> impl Future<Output = Result<Self::Response, FeedError>> + Send;
}
