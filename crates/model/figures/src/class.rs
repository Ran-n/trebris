/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.384144
+ Revised: 	2026/12/26 19:35:42.384144
*/

//! Kinds of things as the graphs group them.

use trebris_ledger::AssetKind;

/// A group of assets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    /// Homes, flats, land.
    Property,
    /// Currencies.
    Money,
    /// Shares, funds, bonds.
    Shares,
    /// Cars, motorbikes.
    Vehicles,
    /// Metals.
    Metals,
    /// Crypto.
    Crypto,
    /// Trading cards.
    Cards,
    /// The rest.
    Other,
}

/// How fast something could be turned into money to spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Speed {
    /// It is money.
    Today,
    /// Within days.
    Days,
    /// Within weeks.
    Weeks,
    /// Months or more.
    Months,
}

impl Class {
    /// The group of a kind of asset.
    #[must_use]
    pub fn of(kind: &AssetKind) -> Self {
        match kind {
            AssetKind::Currency => Self::Money,
            AssetKind::Coin(_) => Self::Crypto,
            AssetKind::Share(_) => Self::Shares,
            AssetKind::Metal | AssetKind::MetalItem(_) => Self::Metals,
            AssetKind::Card(_) | AssetKind::CardItem(_) => Self::Cards,
            AssetKind::Property(_) => Self::Property,
            AssetKind::Vehicle(_) => Self::Vehicles,
            AssetKind::Other => Self::Other,
        }
    }

    /// Whether the market prices it: shares, crypto and metals.
    #[must_use]
    pub fn is_investment(self) -> bool {
        matches!(self, Self::Shares | Self::Crypto | Self::Metals)
    }

    /// How fast it turns into money.
    #[must_use]
    pub fn speed(self) -> Speed {
        match self {
            Self::Money => Speed::Today,
            Self::Shares | Self::Crypto => Speed::Days,
            Self::Metals | Self::Cards | Self::Vehicles | Self::Other => Speed::Weeks,
            Self::Property => Speed::Months,
        }
    }
}
