use crate::{FeedError, RawResponse};

pub trait Indexer {
    type IndexedData: ToString;
    fn fetch(&self) -> impl Future<Output = Result<RawResponse, FeedError>>;
    fn save(&self, data: Self::IndexedData) -> impl Future<Output = Result<(), FeedError>>;
    fn index(&self) -> impl Future<Output = Result<(), FeedError>>;
}
