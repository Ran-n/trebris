/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.859710
+ Revised: 	2026/12/26 19:21:19.859710
*/

//! Categories, tags and the people and businesses money goes to.

use crate::{CategoryId, PartyId, TagId};
use serde::{Deserialize, Serialize};

/// Which way money of a category goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowKind {
    /// Out.
    Spending,
    /// In.
    Income,
}

/// Where a category stands: on top with a kind of its own, or under another whose kind it takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// On top.
    Top(FlowKind),
    /// Under this one.
    Under(CategoryId),
}

/// What kind of thing money went on or came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    /// Its id.
    pub id: CategoryId,
    /// Its name.
    pub name: String,
    /// The icon's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// Where it stands.
    pub place: Place,
}

/// What money was for, across categories: "Paris 2026".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    /// Its id.
    pub id: TagId,
    /// Its name.
    pub name: String,
}

/// A person or business.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party {
    /// Its id.
    pub id: PartyId,
    /// Its name.
    pub name: String,
}
