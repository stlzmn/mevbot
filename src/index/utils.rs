use alloy::{
    network::Network,
    primitives::{Address, address},
    providers::Provider,
};
use std::cmp::Ordering;
use std::sync::Arc;

use crate::{IndexerError, PoolIndexer, PoolTokens, get_token_addr_pair};

pub async fn make_pool_key<P: Provider<N>, N: Network>(
    provider: Arc<P>,
    pool_addr: Address,
) -> Result<String, IndexerError> {
    let PoolTokens(addr0, addr1) = get_token_addr_pair(provider.clone(), pool_addr)
        .await
        .map_err(|_| IndexerError::PoolKeyCreation)?;

    pair_addrs(addr0, addr1).ok_or(IndexerError::PoolKeyCreation)
}

pub fn pair_addrs(t0: Address, t1: Address) -> Option<String> {
    match t0.cmp(&t1) {
        Ordering::Equal => None,
        Ordering::Less => Some(format!("{}{}", t0, t1)),
        Ordering::Greater => Some(format!("{}{}", t1, t0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_from_token_pair() {
        let addr0 = address!("0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48");
        let addr1 = address!("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2");

        let res = pair_addrs(addr0, addr1);
        assert_eq!(
            res.unwrap(),
            "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb480xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
                .to_string()
        );
        let res = pair_addrs(addr1, addr0);
        assert_eq!(
            res.unwrap(),
            "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb480xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
                .to_string()
        );
    }
}
