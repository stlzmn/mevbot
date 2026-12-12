use alloy::network::{NetworkTransactionBuilder, TransactionBuilder};
use alloy::primitives::aliases::U24;
use alloy::primitives::{Address, Bytes, U160, U256};
use alloy::providers::Provider;
use alloy::rpc::types::TransactionRequest;
use alloy::sol;
use alloy::sol_types::{SolCall, SolValue};
use revm::context::result::{ExecutionResult, Output};
use revm::primitives::keccak256;
use revm::state::{AccountInfo, Bytecode};
use revm::{Context, MainContext, primitives::TxKind};
use revm::{ExecuteEvm, MainBuilder};

use crate::{AlloyCacheDB, QuoteExactInputSingleParams, RevmProvider, quoteExactInputSingleCall};

pub fn build_tx(to: Address, from: Address, calldata: Bytes, base_fee: u128) -> TransactionRequest {
    TransactionRequest::default()
        .to(to)
        .from(from)
        .with_input(calldata)
        .nonce(0)
        .gas_limit(1000000)
        .max_fee_per_gas(base_fee)
        .max_priority_fee_per_gas(0)
        .build_unsigned()
        .unwrap()
        .into()
}

pub fn quote_calldata(token_in: Address, token_out: Address, amount_in: &U256, fee: u32) -> Bytes {
    let zero_for_one = token_in < token_out;

    let sqrt_price_limit: U160 = if zero_for_one {
        "4295128749".parse().unwrap()
    } else {
        "1461446703485210103287273052203988822378723970341"
            .parse()
            .unwrap()
    };

    let params = QuoteExactInputSingleParams {
        tokenIn: token_in,
        tokenOut: token_out,
        amountIn: amount_in.clone(),
        fee: U24::from(fee),
        sqrtPriceLimitX96: sqrt_price_limit,
    };
    Bytes::from(quoteExactInputSingleCall { params }.abi_encode())
}

pub fn decode_quote_response(response: Bytes) -> eyre::Result<u128> {
    let (amount_out, _, _, _) = <(u128, u128, u128, u128)>::abi_decode(&response)?;
    Ok(amount_out)
}

pub fn revm_revert(
    from: Address,
    to: Address,
    calldata: Bytes,
    cache_db: &mut AlloyCacheDB,
) -> eyre::Result<Bytes> {
    let mut evm = Context::mainnet()
        .with_db(cache_db)
        .modify_tx_chained(|tx| {
            tx.caller = from;
            tx.kind = TxKind::Call(to);
            tx.data = calldata;
            tx.value = U256::ZERO;
        })
        .build_mainnet();

    let ref_tx = evm.replay().unwrap();
    let result = ref_tx.result;

    let value = match result {
        ExecutionResult::Revert { output: value, .. } => value,
        _ => {
            eyre::bail!("execution failed")
        }
    };

    Ok(value)
}
pub fn revm_call(
    from: Address,
    to: Address,
    calldata: Bytes,
    cache_db: &mut AlloyCacheDB,
) -> eyre::Result<Bytes> {
    let mut evm = Context::mainnet()
        .with_db(cache_db)
        .modify_tx_chained(|tx| {
            tx.caller = from;
            tx.kind = TxKind::Call(to);
            tx.data = calldata;
            tx.value = U256::ZERO;
        })
        .build_mainnet();

    let ref_tx = evm.replay().unwrap();
    let result = ref_tx.result;

    let value = match result {
        ExecutionResult::Success {
            output: Output::Call(value),
            ..
        } => value,
        _result => {
            eyre::bail!("execution failed")
        }
    };

    Ok(value)
}

pub async fn init_account(
    address: Address,
    cache_db: &mut AlloyCacheDB,
    provider: RevmProvider,
) -> eyre::Result<()> {
    let cache_key = format!("bytecode-{:?}", address);
    let bytecode = match cacache::read(&cache_dir(), cache_key.clone()).await {
        Ok(bytecode) => {
            let bytecode = Bytes::from(bytecode);
            Bytecode::new_raw(bytecode)
        }
        Err(_e) => {
            let bytecode = provider.get_code_at(address).await?;
            let bytecode_result = Bytecode::new_raw(bytecode.clone());
            let bytecode = bytecode.to_vec();
            cacache::write(&cache_dir(), cache_key, bytecode.clone()).await?;
            bytecode_result
        }
    };
    let code_hash = bytecode.hash_slow();
    let acc_info = AccountInfo {
        account_id: None,
        balance: U256::ZERO,
        nonce: 0_u64,
        code: Some(bytecode),
        code_hash,
    };
    cache_db.insert_account_info(address, acc_info);
    Ok(())
}

pub fn init_account_with_bytecode(
    address: Address,
    bytecode: Bytecode,
    cache_db: &mut AlloyCacheDB,
) -> eyre::Result<()> {
    let code_hash = bytecode.hash_slow();
    let acc_info = AccountInfo {
        account_id: None,
        balance: U256::ZERO,
        nonce: 0_u64,
        code: Some(bytecode),
        code_hash,
    };

    cache_db.insert_account_info(address, acc_info);
    Ok(())
}

pub fn insert_mapping_storage_slot(
    contract: Address,
    slot: U256,
    slot_address: Address,
    value: U256,
    cache_db: &mut AlloyCacheDB,
) -> eyre::Result<()> {
    let hashed_balance_slot = keccak256((slot_address, slot).abi_encode());

    cache_db.insert_account_storage(contract, hashed_balance_slot.into(), value)?;
    Ok(())
}

fn cache_dir() -> String {
    ".evm_cache".to_string()
}

sol! {
    function getAmountOut(
        address pool,
        bool zeroForOne,
        uint256 amountIn
    ) external;
}

pub fn get_amount_out_calldata(
    pool: Address,
    token_in: Address,
    token_out: Address,
    amount_in: U256,
) -> Bytes {
    Bytes::from(
        getAmountOutCall {
            pool,
            zeroForOne: token_in < token_out,
            amountIn: amount_in,
        }
        .abi_encode(),
    )
}

pub fn decode_get_amount_out_response(response: Bytes) -> eyre::Result<u128> {
    let value = response.to_vec();
    let last_64_bytes = &value[value.len() - 64..];

    let (a, b) = match <(i128, i128)>::abi_decode(last_64_bytes) {
        Ok((a, b)) => (a, b),
        Err(e) => eyre::bail!("'getAmountOut' decode failed: {:?}", e),
    };
    let value_out = std::cmp::min(a, b);
    let value_out = -value_out;
    Ok(value_out as u128)
}

// use revm::primitives::{Address, U256};
//
// use crate::{
//     CUSTOM_QUOTER_ADDR, ME, RevmProvider,
//     chain::{
//         helpers::{get_amount_out_calldata, revm_revert},
//         state::ChainState,
//     },
// };
//
// pub struct Quoter {
//     pub provider: RevmProvider,
//     pub state: ChainState,
// }
//
// impl Quoter {
//     pub fn new(provider: RevmProvider, state: ChainState) -> Self {
//         Self { provider, state }
//     }
// }
//
// #[derive(Debug)]
// pub struct Quota {
//     token_in: Address,
//     token_out: Address,
//     amount: U256,
// }
//
// impl Quoter {
//     pub fn quote(
//         &mut self,
//         pool: Address,
//         token_in: Address,
//         token_out: Address,
//         volume: U256,
//     ) -> eyre::Result<Quota> {
//         let calldata = get_amount_out_calldata(pool, token_in, token_out, volume);
//         let response = revm_revert(ME, CUSTOM_QUOTER_ADDR, calldata, &mut self.state.db)?;
//         // let amount_out = decode_get_amount_out_response(response)?;
//         Ok(Quota {
//             token_in,
//             token_out,
//             amount: U256::from(9999),
//         })
//     }
//
//     pub fn quote_many(
//         &mut self,
//         pool: Address,
//         token_in: Address,
//         token_out: Address,
//         volumes: Vec<U256>,
//     ) -> impl Iterator<Item = eyre::Result<Quota>> {
//         volumes
//             .into_iter()
//             .map(move |vol| self.quote(pool, token_in, token_out, vol))
//     }
// }
