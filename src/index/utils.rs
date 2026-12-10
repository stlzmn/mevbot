use alloy::{network::Network, primitives::Address, providers::Provider};
use std::cmp::Ordering;
use std::sync::Arc;

use crate::{AddressPair, IndexerError, Pool, get_token_addr_pair, get_token_info};

pub async fn make_pool_key<P: Provider<N>, N: Network>(
    provider: Arc<P>,
    pool_addr: Address,
) -> Result<AddressPair, IndexerError> {
    let AddressPair(addr0, addr1) = get_token_addr_pair(provider.clone(), pool_addr)
        .await
        .map_err(|_| IndexerError::PoolKeyCreation)?;

    pair_addrs(addr0, addr1).ok_or(IndexerError::PoolKeyCreation)
}

pub async fn fetch_pool_info<P: Provider<N>, N: Network>(
    provider: Arc<P>,
    address: Address,
) -> Result<Pool, IndexerError> {
    let AddressPair(addr0, addr1) = get_token_addr_pair(provider.clone(), address)
        .await
        .map_err(|_| IndexerError::PoolKeyCreation)?;
    let (token0, token1) = tokio::try_join!(
        async {
            get_token_info(provider.clone(), addr0)
                .await
                .map_err(|_| IndexerError::PoolKeyCreation)
        },
        async {
            get_token_info(provider.clone(), addr1)
                .await
                .map_err(|_| IndexerError::PoolKeyCreation)
        },
    )?;

    Ok(Pool {
        moniker: "".into(),
        address,
        token0,
        token1,
    })
}

pub fn pair_addrs(t0: Address, t1: Address) -> Option<AddressPair> {
    match t0.cmp(&t1) {
        Ordering::Equal => None,
        Ordering::Less => Some(AddressPair(t0, t1)),
        Ordering::Greater => Some(AddressPair(t1, t0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy::primitives::address;

    #[test]
    fn test_key_from_token_pair() {
        let addr0 = address!("0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48");
        let addr1 = address!("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2");

        let res = pair_addrs(addr0, addr1);
        assert_eq!(res.unwrap(), AddressPair(addr0, addr1));
        let res = pair_addrs(addr1, addr0);
        assert_eq!(res.unwrap(), AddressPair(addr0, addr1));
    }
}
