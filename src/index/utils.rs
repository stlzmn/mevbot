use alloy::primitives::Address;
use std::cmp::Ordering;

use crate::AddressPair;

pub fn pair_addrs(t0: Address, t1: Address) -> Option<AddressPair> {
    match t0.cmp(&t1) {
        Ordering::Equal => None,
        Ordering::Less => Some(AddressPair(t0, t1)),
        Ordering::Greater => Some(AddressPair(t1, t0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy::primitives::address;

    #[test]
    fn test_key_from_token_pair() {
        let addr0 = address!("0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48");
        let addr1 = address!("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2");

        let res = pair_addrs(addr0, addr1);
        assert_eq!(res.unwrap(), AddressPair(addr0, addr1));
        let res = pair_addrs(addr1, addr0);
        assert_eq!(res.unwrap(), AddressPair(addr0, addr1));
    }
}
