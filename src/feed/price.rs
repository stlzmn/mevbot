use alloy::primitives::U256;

pub trait PricePair: Sized {
    fn from_prices(price0: U256, price1: U256) -> Self;
    fn price0(&self) -> U256;
    fn price1(&self) -> U256;
    fn diff(&self) -> U256 {
        self.price0().wrapping_sub(self.price1())
    }
}

#[derive(Debug)]
pub struct AaveWeth(U256, U256);
impl PricePair for AaveWeth {
    fn from_prices(price0: U256, price1: U256) -> Self {
        AaveWeth(price0, price1)
    }

    fn price0(&self) -> U256 {
        self.0
    }

    fn price1(&self) -> U256 {
        self.1
    }
}
