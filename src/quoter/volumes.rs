use alloy::primitives::U256;
use revm::primitives::ONE_ETHER;
use std::ops::Div;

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
