use url::Url;

use crate::{FeedError, HttpClient};

pub trait Client {
    type Request;
    type Response;
    fn request(
        &self,
        request: Self::Request,
    ) -> impl Future<Output = Result<Self::Response, FeedError>> + Send;
}
