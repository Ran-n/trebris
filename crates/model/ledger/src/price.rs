/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.729445
+ Revised: 	2026/12/26 19:21:19.729445
*/

//! What one of an asset was worth in another.

use crate::{AssetId, Date, Decimal};
use serde::{Deserialize, Serialize};

/// The source of a price the person typed.
pub const BY_HAND: &str = "you";

/// What one of `asset` was worth on a day, according to a source. The first four fields name it: two sources may
/// disagree about one day, and both are kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Price {
    /// The asset.
    pub asset: AssetId,
    /// What it is counted in.
    pub in_asset: AssetId,
    /// Who says so; [`BY_HAND`] for the person.
    pub source: String,
    /// The day.
    pub on: Date,
    /// How much one was worth.
    pub price: Decimal,
}

/// How a typed price drifts from a day on, for a car or a home without a market price.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estimate {
    /// The asset.
    pub asset: AssetId,
    /// The first day it holds.
    pub from: Date,
    /// Percent a year.
    pub yearly_percent: Decimal,
}
