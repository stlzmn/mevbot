use alloy::{
    network::Ethereum,
    primitives::{Address, U32, aliases::U112},
    providers::{
        Identity, RootProvider,
        fillers::{BlobGasFiller, ChainIdFiller, FillProvider, GasFiller, JoinFill, NonceFiller},
    },
    signers::k256::elliptic_curve::consts::U11,
};

use alloy::primitives::U256;
use revm::{
    database::{AlloyDB, CacheDB, WrapDatabaseAsync},
    primitives::ONE_ETHER,
};
use std::{ops::Div, sync::Arc};

pub struct PoolReserves {
    pub reserve0: U112,
    pub reserve1: U11,
    pub block_timestamp: U32,
}

pub struct Volumes(pub Vec<U256>);

impl Default for Volumes {
    fn default() -> Self {
        let count = 100;
        let start = U256::ZERO;
        let mut volumes = vec![];
        let distance = U256::from(ONE_ETHER).div(U256::from(10)) - start;
        let step = distance / U256::from(count);

        for i in 1..(count + 1) {
            let current = start + step * U256::from(i);
            volumes.push(current);
        }

        volumes.reverse();
        Self(volumes)
    }
}

pub type AlloyCacheDB = CacheDB<WrapDatabaseAsync<AlloyDB<Ethereum, RevmProvider>>>;

pub type RevmProvider = Arc<
    FillProvider<
        JoinFill<
            Identity,
            JoinFill<GasFiller, JoinFill<BlobGasFiller, JoinFill<NonceFiller, ChainIdFiller>>>,
        >,
        RootProvider,
    >,
>;
