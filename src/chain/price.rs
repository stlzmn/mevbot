use alloy::primitives::U256;

pub struct Quota {
    price: U256,
    timestamp: u32,
}

pub struct Price {
    zero_for_one: U256,
    one_for_zero: U256,
}

pub trait PoolInterface {
    async fn price(&self) -> Price;
}

pub struct V2;

impl PoolInterface for V2 {
    fn price(&self) -> impl Future<Output = Price> {
        println!("V2 quoter");
        async move {
            Price {
                zero_for_one: U256::from(222),
                one_for_zero: U256::from(123),
            }
        }
    }
}

pub struct V3;

impl PoolInterface for V3 {
    fn price(&self) -> impl Future<Output = Price> {
        println!("V3 quoter");
        async move {
            Price {
                zero_for_one: U256::from(222),
                one_for_zero: U256::from(123),
            }
        }
    }
}

pub struct V4;

impl PoolInterface for V4 {
    fn price(&self) -> impl Future<Output = Price> {
        println!("V4 quoter");
        async move {
            Price {
                zero_for_one: U256::from(222),
                one_for_zero: U256::from(123),
            }
        }
    }
}

pub struct Quoter<P> {
    interface: P,
}

impl<P: PoolInterface> Quoter<P> {
    pub async fn quota(&self) -> Quota {
        let price = self.interface.price().await;
        Quota {
            price: price.zero_for_one,
            timestamp: 1,
        }
    }
}
