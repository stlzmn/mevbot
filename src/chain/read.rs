use crate::{
    AddressPair, ERC20, Pool, Slot0Storage, TokenInfo,
    chain::{contracts::LiquidityPool, contracts::V2Pool, contracts::V3Pool, error::ChainError},
};
use alloy::{
    network::Network,
    primitives::{Address, U256, aliases::U112},
    providers::Provider,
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

pub async fn get_reserves<P, N>(
    p: Arc<P>,
    address: Address,
) -> Result<(U112, U112, u32), ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let erc20 = LiquidityPool::new(address, p);
    let reserves = erc20
        .getReserves()
        .call()
        .await
        .map_err(|_| ChainError::PoolReservesFetch)?;
    Ok((reserves._0, reserves._1, reserves._2))
}

pub async fn get_token_info<P: Provider<N>, N: Network>(
    p: Arc<P>,
    address: Address,
) -> Result<TokenInfo, ChainError> {
    let erc20 = ERC20::new(address, p);
    let (symbol, decimals) = tokio::try_join!(
        async {
            erc20
                .symbol()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
        async {
            erc20
                .decimals()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        }
    )?;
    Ok(TokenInfo {
        symbol,
        address,
        decimals,
    })
}

pub async fn get_pool_info<P, N>(p: Arc<P>, address: Address) -> Result<Pool, ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let lp = LiquidityPool::new(address, p.clone());
    let (symbol, token0_address, token1_address) = tokio::try_join!(
        async {
            lp.symbol()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
        async {
            lp.token0()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
        async {
            lp.token1()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
    )?;
    let (token0, token1) = tokio::try_join!(
        async {
            get_token_info(p.clone(), token0_address)
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
        async {
            get_token_info(p.clone(), token1_address)
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
    )?;

    let swap_kind = determine_pool_type(p.clone(), address).await.unwrap();

    Ok(Pool {
        symbol,
        address,
        token0,
        token1,
        swap_kind,
    })
}

pub async fn get_token_addr_pair<P, N>(
    p: Arc<P>,
    address: Address,
) -> Result<AddressPair, ChainError>
where
    P: Provider<N>,
    N: Network,
{
    let lp = LiquidityPool::new(address, p);
    let (token0, token1) = tokio::try_join!(
        async {
            lp.token0()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        },
        async {
            lp.token1()
                .call()
                .await
                .map_err(|_| ChainError::TokenAddressFetch)
        }
    )?;

    Ok(AddressPair(token0, token1))
}

pub async fn determine_pool_type<P: Provider<N>, N: Network>(
    p: Arc<P>,
    address: Address,
) -> Result<u8, ChainError> {
    let v2 = V2Pool::new(address, p.clone());

    if v2.getReserves().call().await.is_ok() {
        return Ok(2);
    }

    let v3 = V3Pool::new(address, p.clone());
    if v3.fee().call().await.is_ok() && v3.tickSpacing().call().await.is_ok() {
        return Ok(3);
    }

    Ok(4)
}

pub async fn get_actual_fee<P: Provider<N>, N: Network>(p: Arc<P>) -> Result<U256, ChainError> {
    let fee_estimated = p
        .estimate_eip1559_fees()
        .await
        .map_err(|e| eyre::eyre!("Failed to estimate fee {e}"))?;

    Ok(U256::from(fee_estimated.max_fee_per_gas))
}
