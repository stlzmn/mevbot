use std::{ops::Div, str::FromStr};

use alloy::primitives::{Bytes, U256};
use revm::{
    database::{AlloyDB, CacheDB, WrapDatabaseAsync},
    state::Bytecode,
};

use crate::{
    AlloyCacheDB, CUSTOM_QUOTER_ADDR, ME, RevmProvider, USDC_ADDR, V3_POOL_500_ADDR,
    V3_POOL_3000_ADDR, WETH_ADDR,
    chain::helpers::{init_account, init_account_with_bytecode, insert_mapping_storage_slot},
};

pub struct ChainState {
    pub db: AlloyCacheDB,
}

// Stub for testing
pub async fn init_chain_state(provider: RevmProvider) -> eyre::Result<ChainState> {
    let mut db = CacheDB::new(
        WrapDatabaseAsync::new(AlloyDB::new(provider.clone(), Default::default())).unwrap(),
    );

    init_account(ME, &mut db, provider.clone()).await?;
    init_account(V3_POOL_3000_ADDR, &mut db, provider.clone()).await?;
    init_account(V3_POOL_500_ADDR, &mut db, provider.clone()).await?;

    let mocked_erc20 = include_str!("../bytecode/generic_erc20.hex");
    let mocked_erc20 = Bytes::from_str(mocked_erc20.trim()).unwrap();
    let mocked_erc20 = Bytecode::new_raw(mocked_erc20);

    init_account_with_bytecode(WETH_ADDR, mocked_erc20.clone(), &mut db)?;
    init_account_with_bytecode(USDC_ADDR, mocked_erc20.clone(), &mut db)?;

    let mocked_balance = U256::MAX.div(U256::from(2));

    insert_mapping_storage_slot(
        WETH_ADDR,
        U256::ZERO,
        V3_POOL_3000_ADDR,
        mocked_balance,
        &mut db,
    )?;
    insert_mapping_storage_slot(
        USDC_ADDR,
        U256::ZERO,
        V3_POOL_3000_ADDR,
        mocked_balance,
        &mut db,
    )?;
    insert_mapping_storage_slot(
        WETH_ADDR,
        U256::ZERO,
        V3_POOL_500_ADDR,
        mocked_balance,
        &mut db,
    )?;
    insert_mapping_storage_slot(
        USDC_ADDR,
        U256::ZERO,
        V3_POOL_500_ADDR,
        mocked_balance,
        &mut db,
    )?;

    let mocked_custom_quoter = include_str!("../bytecode/uni_v3_quoter.hex");
    let mocked_custom_quoter = Bytes::from_str(mocked_custom_quoter.trim()).unwrap();
    let mocked_custom_quoter = Bytecode::new_raw(mocked_custom_quoter);
    init_account_with_bytecode(CUSTOM_QUOTER_ADDR, mocked_custom_quoter, &mut db)?;

    Ok(ChainState { db })
}
