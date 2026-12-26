/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.480200
+ Revised: 	2026/12/26 19:21:19.480200
*/

//! Anything an amount can be held of.

use crate::{AssetId, Date, Decimal, TagId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Anything an amount can be held of: euros, bitcoin, shares, grams of gold, a flat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    /// Its id.
    pub id: AssetId,
    /// Its name.
    pub name: String,
    /// `€`, `BTC`, a ticker; empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub symbol: String,
    /// The most decimals an amount of it may have.
    pub decimals: u8,
    /// The day it was put away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_on: Option<Date>,
    /// What it is, with what only that kind has.
    #[serde(flatten)]
    pub kind: AssetKind,
    /// Its tags.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<TagId>,
}

/// What an asset is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "about", rename_all = "snake_case")]
pub enum AssetKind {
    /// Money of a country. Its id is its ISO 4217 code, or the person's own.
    Currency,
    /// A cryptocurrency or token.
    Coin(CoinInfo),
    /// A share, a fund or a bond.
    Share(Share),
    /// A gram of pure metal.
    Metal,
    /// A piece of metal.
    MetalItem(MetalItem),
    /// A trading card as the catalogue knows it.
    Card(CardInfo),
    /// One copy of a card.
    CardItem(CardItem),
    /// A home, a flat, land.
    Property(Property),
    /// A car, a motorbike.
    Vehicle(Vehicle),
    /// Anything else.
    Other,
}

/// Where a coin lives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoinInfo {
    /// The network, when the coin is a token on another's.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub network: String,
    /// The token's contract there.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub contract: String,
}

/// What a share is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Share {
    /// The ISIN, if known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub isin: String,
    /// A share, a fund or a bond.
    pub form: ShareForm,
}

/// The forms a share takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareForm {
    /// Part of a company.
    Share,
    /// A fund.
    Fund,
    /// A bond.
    Bond,
}

/// The shape of a piece of metal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetalForm {
    /// A bar.
    Bar,
    /// A coin.
    Coin,
    /// Jewellery.
    Jewellery,
    /// Scrap, wire, lumps.
    Raw,
}

/// A piece of metal. It is worth weight × purity × the metal's price × `market_percent`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetalItem {
    /// The metal.
    pub metal: AssetId,
    /// Its shape.
    pub form: MetalForm,
    /// Its weight in grams.
    pub weight_g: Decimal,
    /// How much of it is that metal: 0.9999.
    pub purity: Decimal,
    /// Who vouches for it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub certifier: String,
    /// The certificate's number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub certificate_no: String,
    /// The part of the market price it fetches: 100 certified, 85 raw to begin with.
    pub market_percent: Decimal,
}

/// A card in its catalogue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardInfo {
    /// The game.
    pub game: String,
    /// The set's code.
    #[serde(default)]
    pub set_code: String,
    /// The number in the set.
    #[serde(default)]
    pub number: String,
    /// The variant.
    #[serde(default)]
    pub variant: String,
}

/// One copy of a card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardItem {
    /// The card, when it is in the catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<AssetId>,
    /// Its language.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
    /// Its condition.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// Who graded it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub grader: String,
    /// The grade.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub grade: String,
    /// The certificate's number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub certificate_no: String,
}

/// What a property is used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyUse {
    /// The person lives in it.
    Home,
    /// Somebody rents it.
    Rented,
    /// Anything else.
    Other,
}

/// A home, a flat, land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Property {
    /// Where it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// What it is used for.
    pub used_as: PropertyUse,
    /// Its area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area_m2: Option<Decimal>,
}

/// A car, a motorbike.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vehicle {
    /// Make and model.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub make_and_model: String,
    /// When it was first registered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_registered_on: Option<Date>,
}
