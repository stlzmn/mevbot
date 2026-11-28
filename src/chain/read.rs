use crate::{Slot0Storage, chain::error::ChainError};
use alloy::{
    network::Network,
    primitives::{Address, U32, U256, aliases::U112},
    providers::Provider,
    signers::k256::elliptic_curve::consts::U11,
    sol,
};
use std::sync::Arc;

pub async fn slot0_data<P, N>(p: Arc<P>, address: Address) -> Result<Slot0Storage, ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let storage0: Slot0Storage = p
        .get_storage_at(address, U256::from(0))
        .await
        .map_err(|_| ChainError::SlotInfoFetch)?
        .into();
    Ok(storage0)
}

pub struct PoolReserves {
    reserve0: U112,
    reserve1: U11,
    block_timestamp: U32,
}

sol! {
    #[sol(rpc)]
    contract ERC20 {
        function getReserves() public view returns (uint112, uint112, uint32);
        function token0() public view returns (address);
        function token1() public view returns (address);
    }
}

pub async fn get_reserves<P, N>(
    p: Arc<P>,
    address: Address,
) -> Result<(U112, U112, u32), ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let erc20 = ERC20::new(address, p);
    let reserves = erc20
        .getReserves()
        .call()
        .await
        .map_err(|_| ChainError::PoolReservesFetch)?;
    Ok((reserves._0, reserves._1, reserves._2))
}

pub struct PoolTokens {
    pub token0: Address,
    pub token1: Address,
}

pub async fn get_tokens<P, N>(p: Arc<P>, address: Address) -> Result<PoolTokens, ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let erc20 = ERC20::new(address, p);
    let token0 = erc20
        .token0()
        .call()
        .await
        .map_err(|_| ChainError::TokenAddressFetch)?;
    let token1 = erc20
        .token1()
        .call()
        .await
        .map_err(|_| ChainError::TokenAddressFetch)?;

    Ok(PoolTokens { token0, token1 })
}
