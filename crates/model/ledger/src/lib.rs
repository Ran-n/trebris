/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:21:19.619103
+ Revised: 	2026/12/26 21:10:15.306977
*/

//! The ledger: what a person holds, what happened to it, and what one thing was worth in another. The model is
//! `docs/data-model.md`; every rule it lists is checked here, so a device, a browser and a synced copy all apply the
//! same ones.
//!
//! Nothing here reads a clock, makes an id or touches a disk. A change is a [`Change`]: whole rows put or dropped
//! together. [`Book::accept`] checks one and turns it into an [`Entry`] of the log; [`Book::replay`] rebuilds the book
//! from entries in whatever order they come.

mod account;
mod asset;
mod book;
mod entry;
mod event;
mod id;
mod plan;
mod price;
mod row;
mod rules;
mod sorting;

pub use account::{Account, AccountKind, Loan, Repayment};
pub use asset::{
    Asset, AssetKind, CardInfo, CardItem, CoinInfo, MetalForm, MetalItem, Property, PropertyUse, Share, ShareForm,
    Vehicle,
};
pub use book::{Book, Table};
pub use entry::{Entry, EntryError, FORMAT, Stamp};
pub use event::{Event, EventKind, Paid, Posting};
pub use id::{AccountId, AssetId, CategoryId, EventId, GoalId, PartyId, RecurringId, TagId};
pub use plan::{Done, Goal, GoalKind, Period, Recurring};
pub use price::{BY_HAND, Estimate, Price};
pub use row::{Change, Key, Row};
pub use rules::Broken;
pub use sorting::{Category, FlowKind, Party, Place, Tag};

pub use jiff::civil::{Date, Time};
pub use rust_decimal::{Decimal, RoundingStrategy as Rounding};
