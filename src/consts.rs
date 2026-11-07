use crate::token::Token;
use alloy::primitives::{Address, address};

const USCD: Token = Token {
    address: address!("0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"),
    decimals: 6,
};

const WETH: Token = Token {
    address: address!("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"),
    decimals: 18,
};

const UNISWAP_FACTORY_V3: Address = address!("0x1F98431c8aD98523631AE4a59f267346ea31F984");
