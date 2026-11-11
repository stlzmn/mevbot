use alloy::primitives::U256;

pub fn u256_to_f64(sqrt_price_x96: U256) -> f64 {
    let limbs = sqrt_price_x96.as_limbs();
    (limbs[0] as f64)
        + (limbs[1] as f64) * 2_f64.powi(64)
        + (limbs[2] as f64) * 2_f64.powi(128)
        + (limbs[3] as f64) * 2_f64.powi(192)
}
