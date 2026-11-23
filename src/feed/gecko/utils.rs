use std::cmp::Ordering;

pub fn pair_addrs(t0: &str, t1: &str) -> Option<String> {
    let addr0 = t0.split('_').collect::<Vec<&str>>().into_iter().last()?;
    let addr1 = t1.split('_').collect::<Vec<&str>>().into_iter().last()?;
    match addr0.cmp(addr1) {
        Ordering::Equal => None,
        Ordering::Less => Some(format!("{}{}", addr0, addr1)),
        Ordering::Greater => Some(format!("{}{}", addr1, addr0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_from_token_pair() {
        let addr0 = "eth_0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48";
        let addr1 = "eth_0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2";

        let res = pair_addrs(addr0, addr1);
        assert_eq!(
            res.unwrap(),
            "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb480xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
                .to_string()
        );
        let res = pair_addrs(addr1, addr0);
        assert_eq!(
            res.unwrap(),
            "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb480xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
                .to_string()
        );
    }
}
