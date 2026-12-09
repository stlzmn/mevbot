use revm::primitives::{Address, U256};

use crate::{
    CUSTOM_QUOTER_ADDR, ME,
    quoter::{
        ChainState,
        helpers::{
            RevmProvider, decode_get_amount_out_response, get_amount_out_calldata, revm_revert,
        },
    },
};

pub struct Quoter {
    pub provider: RevmProvider,
    pub state: ChainState,
}

impl Quoter {
    pub fn new(provider: RevmProvider, state: ChainState) -> Self {
        Self { provider, state }
    }
}

#[derive(Debug)]
pub struct Quota {
    token_in: Address,
    token_out: Address,
    amount: U256,
}

impl Quoter {
    pub fn quote(
        &mut self,
        pool: Address,
        token_in: Address,
        token_out: Address,
        volume: U256,
    ) -> eyre::Result<Quota> {
        let calldata = get_amount_out_calldata(pool, token_in, token_out, volume);
        let response = revm_revert(ME, CUSTOM_QUOTER_ADDR, calldata, &mut self.state.db)?;
        // let amount_out = decode_get_amount_out_response(response)?;
        Ok(Quota {
            token_in,
            token_out,
            amount: U256::from(9999),
        })
    }

    fn quote_with_volumes(
        &mut self,
        pool: Address,
        token_in: Address,
        token_out: Address,
        volumes: Vec<U256>,
    ) -> impl Iterator<Item = eyre::Result<Quota>> {
        volumes
            .into_iter()
            .map(move |vol| self.quote(pool, token_in, token_out, vol))
    }
}
