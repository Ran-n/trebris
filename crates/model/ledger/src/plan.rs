/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.666726
+ Revised: 	2026/12/26 19:21:19.666726
*/

//! What should happen: repeating money and goals.

use crate::{AccountId, AssetId, CategoryId, Date, Decimal, EventId, GoalId, PartyId, RecurringId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How often something repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    /// Weeks.
    Week,
    /// Months.
    Month,
    /// Years.
    Year,
}

/// Money that repeats: a rent, a salary, a subscription.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recurring {
    /// Its id.
    pub id: RecurringId,
    /// Its name.
    pub name: String,
    /// Where it is paid into or from.
    pub account: AccountId,
    /// What it is paid in.
    pub asset: AssetId,
    /// Its category.
    pub category: CategoryId,
    /// Who with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<PartyId>,
    /// The asset it is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<AssetId>,
    /// Every how many periods.
    pub every: u8,
    /// The period.
    pub period: Period,
    /// The first day it is due.
    pub first_due_on: Date,
    /// The last day it may be due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_on: Option<Date>,
    /// How much from each day on; below zero for what is paid. A rise keeps the old figure.
    pub amounts: BTreeMap<Date, Decimal>,
}

/// The event that fulfilled a due date.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    /// What repeats.
    pub recurring: RecurringId,
    /// The day it was due.
    pub due_on: Date,
    /// The event.
    pub event: EventId,
}

/// What a goal measures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalKind {
    /// Everything owned minus everything owed.
    Worth,
    /// An amount in one account.
    Saved(AccountId),
    /// Money kept each month.
    KeepMonthly,
    /// Months of usual spending the money covers.
    Runway,
    /// The part of an asset that is the person's own, in percent.
    Own(AssetId),
}

/// Something to reach.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    /// Its id.
    pub id: GoalId,
    /// Its name.
    pub name: String,
    /// What it measures.
    pub kind: GoalKind,
    /// How much.
    pub target: Decimal,
    /// The day to reach it by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_on: Option<Date>,
}
