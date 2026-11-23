use alloy::primitives::Address;
use chrono::{DateTime, Utc};
use core::fmt;
use futures::stream::Iter;

use crate::{FeedError, HttpResponse, Token};
use serde::{self, Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPools {
    data: Vec<GeckoPoolInfo>,
}

impl IntoIterator for GeckoPools {
    type Item = GeckoPoolInfo;
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPoolInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub n_type: String,
    pub attributes: GeckoPoolAttrib,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoPoolAttrib {
    // base_token_price_usd: f64,
    // base_token_price_native_currency: f64,
    // quote_token_price_usd: f64,
    // quote_token_price_native_currency: f64,
    pub address: Address,
    // pub relationships: TokenRelationships,
    // pool_created_at: DateTime<Utc>,
    // fdv_usd: f64,
    // market_cap_usd: f64,
}
#[derive(Deserialize, Serialize, Debug)]
pub struct TokenRelationships {
    pub base_token: TokenData,
    pub quote_token: TokenData,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct TokenData {
    pub data: GeckoToken,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct GeckoToken {
    pub id: String,
}

impl TryFrom<HttpResponse> for GeckoPools {
    type Error = FeedError;
    fn try_from(value: HttpResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.0)?;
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

impl IntoIterator for GeckoDexes {
    type Item = GeckoDexInfo;
    type IntoIter = std::vec::IntoIter<GeckoDexInfo>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoDexInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub n_type: String,
    pub attributes: GeckoDexAttrib,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoDexAttrib {
    name: String,
}

impl TryFrom<HttpResponse> for GeckoDexes {
    type Error = FeedError;
    fn try_from(value: HttpResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.0)?;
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

impl IntoIterator for GeckoNetworks {
    type Item = GeckoNetworkInfo;
    type IntoIter = std::vec::IntoIter<GeckoNetworkInfo>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoNetworkInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub n_type: String,
    pub attributes: GeckoNetworkAttribs,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeckoNetworkAttribs {
    pub name: String,
    pub coingecko_asset_platform_id: Option<String>,
}

impl TryFrom<HttpResponse> for GeckoNetworks {
    type Error = FeedError;
    fn try_from(value: HttpResponse) -> Result<Self, Self::Error> {
        let parsed = serde_json::from_slice(&value.0)?;
        Ok(parsed)
    }
}

impl fmt::Display for GeckoNetworks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.data)
    }
}
