use alloy::{network::Network, providers::Provider};
use revm::primitives::Address;
use std::sync::Arc;

use crate::{
    ChainError, PoolPrice,
    chain::swaps::{V2, V3, V4},
};

pub enum Quoter {
    V2(V2),
    V3(V3),
    V4(V4),
}

impl Quoter {
    pub async fn price<P: Provider<N>, N: Network>(
        &self,
        p: Arc<P>,
        address: Address,
    ) -> Result<PoolPrice, ChainError> {
        match self {
            Self::V2(q) => q.price(p.clone(), address).await,
            Self::V3(q) => q.price(p.clone(), address).await,
            Self::V4(q) => q.price(p.clone(), address).await,
        }
    }

    pub fn from_version(version: u8) -> Option<Self> {
        match version {
            2 => Some(Self::V2(V2)),
            3 => Some(Self::V3(V3)),
            4 => Some(Self::V4(V4)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    // use super::*;
    // use alloy::primitives::Address;
    //
    // #[tokio::test]
    // async fn create_from_version_test() {
    //     let versions = vec![2, 3, 4];
    //     let quoters = versions
    //         .iter()
    //         .map(|v| Quoter::from_version(v.to_owned()).unwrap())
    //         .collect::<Vec<Quoter>>();
    //     for (quoter, version) in quoters.iter().zip(versions) {
    //         let price = quoter.price(Address::ZERO).await.unwrap();
    //         assert_eq!(price.zero_for_one, version);
    //         assert_eq!(price.one_for_zero, version);
    //     }
    // }
}
