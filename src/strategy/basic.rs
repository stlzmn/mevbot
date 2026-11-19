use crate::PricePair;
use alloy::primitives::U256;

pub fn price_diff<P: PricePair>(pair: &P) -> U256 {
    pair.diff()
}
