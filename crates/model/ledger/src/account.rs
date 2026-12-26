/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.422925
+ Revised: 	2026/12/26 19:21:19.422925
*/

//! Places that hold assets.

use crate::{AccountId, AssetId, Date, Decimal, TagId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What kind of place an account is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// A current account.
    Bank,
    /// A savings account.
    Savings,
    /// Notes and coins.
    Cash,
    /// Shares and funds.
    Broker,
    /// Crypto.
    Wallet,
    /// Things kept: a home, a car, metal, cards.
    Things,
    /// Money owed on a card.
    CreditCard,
    /// Money borrowed; its balance is below zero.
    Loan,
}

/// How a loan is paid back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repayment {
    /// The same payment every month, more of it paying off the loan each time.
    Level,
    /// Interest only; the loan is paid at the end.
    InterestOnly,
}

/// The terms of a loan account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loan {
    /// How it is paid back.
    pub repayment: Repayment,
    /// The day it was lent.
    pub starts_on: Date,
    /// The day of the last payment.
    pub ends_on: Date,
    /// The day of the month a payment is due, 1 to 31; a shorter month takes its last day.
    pub payment_day: i8,
    /// The yearly rate in percent from each day on.
    pub rates: BTreeMap<Date, Decimal>,
    /// What it pays for.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub pays_for: BTreeSet<AssetId>,
}

/// A place that holds assets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Its id.
    pub id: AccountId,
    /// What kind of place it is.
    pub kind: AccountKind,
    /// What the person calls it.
    pub name: String,
    /// The bank, the broker, "for trips": a line under the name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The day it was opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened_on: Option<Date>,
    /// The day it was put away. Its past stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_on: Option<Date>,
    /// The terms, for a loan and only for a loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan: Option<Loan>,
    /// Its tags.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<TagId>,
}
