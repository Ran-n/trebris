/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.526675
+ Revised: 	2026/12/26 19:38:39.252046
*/

//! What happened, and what it added or took.

use crate::{AccountId, AssetId, CategoryId, Date, Decimal, EventId, PartyId, TagId, Time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Why an event is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// It happened: a payment, a salary, a move, a purchase.
    #[default]
    Happened,
    /// What there already was when the person began. Neither income nor spending.
    Opening,
    /// The person set a balance right without knowing why it was off. Neither income nor spending.
    Correction,
}

/// Whether the kind goes without saying.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes the field by reference")]
fn is_usual(kind: &EventKind) -> bool {
    *kind == EventKind::Happened
}

/// Something that happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// Its id.
    pub id: EventId,
    /// Why it is there.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub kind: EventKind,
    /// The day.
    pub on: Date,
    /// The time of day, when it matters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Time>,
    /// A few words; the category's name is shown when there are none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// More words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Who with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<PartyId>,
    /// The socially necessary labour time of what was paid for, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttsn_seconds: Option<u64>,
    /// Its tags.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<TagId>,
    /// What it added or took.
    pub postings: Vec<Posting>,
}

/// An amount of an asset that came into an account or left it.
///
/// It is one of three things: part of an exchange (`exchange`), income or spending (`category`), or, with neither, part
/// of a move between accounts. A fee is both of the first two.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posting {
    /// The account.
    pub account: AccountId,
    /// The asset.
    pub asset: AssetId,
    /// How much came in, or below zero, went out.
    pub amount: Decimal,
    /// The legs of one exchange share a number inside their event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exchange: Option<u8>,
    /// What it was spent on or earned by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<CategoryId>,
    /// The asset it is about: the flat a rent comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<AssetId>,
    /// What was paid long ago for something there at the opening.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid: Option<Paid>,
}

/// What something there at the opening had cost.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paid {
    /// How much, for all of it.
    pub amount: Decimal,
    /// In what.
    pub asset: AssetId,
    /// When, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Date>,
}

impl Posting {
    /// Part of a move.
    #[must_use]
    pub fn moved(account: AccountId, asset: AssetId, amount: Decimal) -> Self {
        Self {
            account,
            asset,
            amount,
            exchange: None,
            category: None,
            about: None,
            paid: None,
        }
    }

    /// Income, or below zero, spending.
    #[must_use]
    pub fn sorted(self, category: CategoryId) -> Self {
        Self {
            category: Some(category),
            ..self
        }
    }

    /// A leg of exchange `number`.
    #[must_use]
    pub fn exchanged(self, number: u8) -> Self {
        Self {
            exchange: Some(number),
            ..self
        }
    }

    /// The same, about `asset`.
    #[must_use]
    pub fn about(self, asset: AssetId) -> Self {
        Self {
            about: Some(asset),
            ..self
        }
    }
}
