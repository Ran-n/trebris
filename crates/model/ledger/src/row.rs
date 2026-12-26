/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.799983
+ Revised: 	2026/12/26 19:21:19.799983
*/

//! Rows of every kind, and changes made of them.

use crate::{
    Account, AccountId, Asset, AssetId, Category, CategoryId, Date, Done, Estimate, Event, EventId, Goal, GoalId,
    Party, PartyId, Price, Recurring, RecurringId, Tag, TagId,
};
use serde::{Deserialize, Serialize};

/// A row of any kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    /// An account.
    Account(Account),
    /// An asset.
    Asset(Asset),
    /// An event with its postings.
    Event(Event),
    /// A category.
    Category(Category),
    /// A tag.
    Tag(Tag),
    /// A person or business.
    Party(Party),
    /// A price.
    Price(Price),
    /// A price's drift.
    Estimate(Estimate),
    /// Repeating money.
    Recurring(Recurring),
    /// A due date come true.
    Done(Done),
    /// A goal.
    Goal(Goal),
}

/// The name of a row of any kind.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    /// An account's.
    Account(AccountId),
    /// An asset's.
    Asset(AssetId),
    /// An event's.
    Event(EventId),
    /// A category's.
    Category(CategoryId),
    /// A tag's.
    Tag(TagId),
    /// A person's or business's.
    Party(PartyId),
    /// A price's: the asset, what it is counted in, the source and the day.
    Price(AssetId, AssetId, String, Date),
    /// A drift's: the asset and its first day.
    Estimate(AssetId, Date),
    /// Repeating money's.
    Recurring(RecurringId),
    /// A due date's.
    Done(RecurringId, Date),
    /// A goal's.
    Goal(GoalId),
}

impl Row {
    /// The row's name.
    #[must_use]
    pub fn key(&self) -> Key {
        match self {
            Self::Account(row) => Key::Account(row.id.clone()),
            Self::Asset(row) => Key::Asset(row.id.clone()),
            Self::Event(row) => Key::Event(row.id.clone()),
            Self::Category(row) => Key::Category(row.id.clone()),
            Self::Tag(row) => Key::Tag(row.id.clone()),
            Self::Party(row) => Key::Party(row.id.clone()),
            Self::Price(row) => Key::Price(row.asset.clone(), row.in_asset.clone(), row.source.clone(), row.on),
            Self::Estimate(row) => Key::Estimate(row.asset.clone(), row.from),
            Self::Recurring(row) => Key::Recurring(row.id.clone()),
            Self::Done(row) => Key::Done(row.recurring.clone(), row.due_on),
            Self::Goal(row) => Key::Goal(row.id.clone()),
        }
    }
}

macro_rules! into_row {
    ($($kind:ident),*) => {$(
        impl From<$kind> for Row {
            fn from(row: $kind) -> Self {
                Self::$kind(row)
            }
        }
    )*};
}
into_row!(
    Account, Asset, Event, Category, Tag, Party, Price, Estimate, Recurring, Done, Goal
);

/// Rows put and dropped together: all of it happens or none does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    /// New rows, and rows that replace the one of the same name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub put: Vec<Row>,
    /// Rows to take away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drop: Vec<Key>,
}

impl Change {
    /// Puts one row.
    #[must_use]
    pub fn put(row: impl Into<Row>) -> Self {
        Self::default().and(row)
    }

    /// Puts one row more.
    #[must_use]
    pub fn and(mut self, row: impl Into<Row>) -> Self {
        self.put.push(row.into());
        self
    }

    /// Drops a row.
    #[must_use]
    pub fn drop(key: Key) -> Self {
        Self::default().without(key)
    }

    /// Drops one row more.
    #[must_use]
    pub fn without(mut self, key: Key) -> Self {
        self.drop.push(key);
        self
    }
}
