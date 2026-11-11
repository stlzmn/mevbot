#[derive(Debug, serde::Deserialize)]
pub struct StrategyConfig {
    pub min_profit_wei: u128,
    pub max_hops: u8,
}
