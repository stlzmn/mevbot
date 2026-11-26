use crate::PricePair;
use alloy::primitives::U256;

pub fn price_diff<P: PricePair>(pair: &P) -> U256 {
    pair.diff()
}
// async fn fetch_price_diff<P, N>(provider: &P, swap_info: &SwapPairInfo) -> Result<U256, FeedError>
// where
//     P: Provider<N>,
//     N: Network,
// {
//     let slot = U256::from(0);
//     let price0 = provider
//         .get_storage_at(swap_info.pool0().address, slot)
//         .await?;
//     let price1 = provider
//         .get_storage_at(swap_info.pool0().address, slot)
//         .await?;
//
//     Ok(price1.wrapping_sub(price0))
// }
