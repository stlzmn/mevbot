use alloy::primitives::Address;
use chrono::{DateTime, Utc};
use core::fmt;

use crate::{FeedError, RawResponse};
use serde::{self, Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPools {
    data: Vec<GeckoPoolInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPoolInfo {
    id: String,
    #[serde(rename = "type")]
    n_type: String,
    attributes: GeckoPoolAttrib,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPoolAttrib {
    base_token_price_usd: f64,
    base_token_price_native_currency: f64,
    quote_token_price_usd: f64,
    quote_token_price_native_currency: f64,
    base_token_price_quote_token: f64,
    quote_token_price_base_token: f64,
    address: String,
    // address: Address,
    name: String,
    // pool_created_at: DateTime<Utc>,
    pool_created_at: String,
    fdv_usd: f64,
    market_cap_usd: f64,
}

impl TryFrom<RawResponse> for GeckoPools {
    type Error = FeedError;
    fn try_from(value: RawResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.body)?;
        Ok(parsed)
    }
}

impl fmt::Display for GeckoPools {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.data)
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoDexes {
    data: Vec<GeckoDexInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoDexInfo {
    id: String,
    #[serde(rename = "type")]
    n_type: String,
    attributes: GeckoDexAttrib,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoDexAttrib {
    name: String,
}

impl TryFrom<RawResponse> for GeckoDexes {
    type Error = FeedError;
    fn try_from(value: RawResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.body)?;
        Ok(parsed)
    }
}

impl fmt::Display for GeckoDexes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.data)
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoNetworks {
    data: Vec<GeckoNetworkInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoNetworkInfo {
    id: String,
    #[serde(rename = "type")]
    n_type: String,
    attributes: GeckoNetworkAttribs,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoNetworkAttribs {
    name: String,
    coingecko_asset_platform_id: Option<String>,
}

impl TryFrom<RawResponse> for GeckoNetworks {
    type Error = FeedError;
    fn try_from(value: RawResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.body)?;
        Ok(parsed)
    }
}

impl fmt::Display for GeckoNetworks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.data)
    }
}
