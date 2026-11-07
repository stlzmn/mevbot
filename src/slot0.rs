use alloy::primitives::U256;

#[derive(Debug)]
pub struct Slot0Storage {
    pub sqrt_price_x96: U256,
    pub tick: U256,
    pub observation_index: U256,
    pub observation_cardinality: U256,
    pub observation_cardinality_next: U256,
    pub fee_protocol: U256,
    pub unlocked: U256,
}

impl From<U256> for Slot0Storage {
    fn from(value: U256) -> Self {
        let one = U256::from(1);
        let mask_160 = (one << 160) - one;
        let sqrt_price_x96 = value & mask_160;

        let mask_24 = (one << 24) - one;
        let raw_tick = (value >> 160) & mask_24;

        let mask_16 = (one << 16) - one;
        let observation_idx = (value >> 184) & mask_16;
        let observation_card = (value >> 200) & mask_16;
        let observation_card_next = (value >> 216) & mask_16;
        let mask_8 = (one << 8) - one;
        let fee_protocol = (value >> 232) & mask_8;
        let unlocked = one << 240;

        Self {
            sqrt_price_x96,
            tick: raw_tick,
            observation_index: observation_idx,
            observation_cardinality: observation_card,
            observation_cardinality_next: observation_card_next,
            fee_protocol,
            unlocked,
        }
    }
}
