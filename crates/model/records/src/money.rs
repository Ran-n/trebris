/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:56.734264
+ Revised: 	2026/12/26 21:10:17.760532
*/

//! Money that came in, was spent, or went from one account to another.

use crate::accounts::event;
use std::collections::BTreeSet;
use trebris_ledger::{
    AccountId, AssetId, Book, CategoryId, Date, Decimal, Event, EventId, EventKind, FlowKind, Place, Posting, TagId,
};

/// A payment or an income as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The event, new or being changed.
    pub event: EventId,
    /// The day.
    pub on: Date,
    /// How much, above zero.
    pub amount: Decimal,
    /// Of what.
    pub currency: AssetId,
    /// From or into which account.
    pub account: AccountId,
    /// What it was for; its kind says whether money came in or went out.
    pub category: CategoryId,
    /// What the person calls it; may be empty.
    pub title: String,
    /// Its tags.
    pub tags: BTreeSet<TagId>,
}

/// The event of a payment or an income. What an event being changed had besides the form stays.
#[must_use]
pub fn written(book: &Book, form: Written) -> Event {
    let amount = match kind_of(book, &form.category) {
        Some(FlowKind::Income) => form.amount,
        _ => -form.amount,
    };
    let before = before(book, &form.event);
    let about = before.postings.first().and_then(|posting| posting.about.clone());
    let posting = Posting::moved(form.account, form.currency, amount).sorted(form.category);
    Event {
        kind: EventKind::Happened,
        on: form.on,
        title: form.title.trim().to_owned(),
        tags: form.tags,
        postings: vec![Posting { about, ..posting }],
        ..before
    }
}

/// Which way money of a category goes.
pub(crate) fn kind_of(book: &Book, category: &CategoryId) -> Option<FlowKind> {
    match &book.categories().get(category)?.place {
        Place::Top(kind) => Some(*kind),
        Place::Under(top) => match book.categories().get(top)?.place {
            Place::Top(kind) => Some(kind),
            Place::Under(_) => None,
        },
    }
}

/// The event as it is, or an empty one to fill in.
fn before(book: &Book, id: &EventId) -> Event {
    let kept = book.events().get(id).cloned();
    kept.unwrap_or_else(|| event(id.as_str(), EventKind::Happened, Date::ZERO))
}

/// Money taken from one account to another, as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The event, new or being changed.
    pub event: EventId,
    /// The day.
    pub on: Date,
    /// How much, above zero.
    pub amount: Decimal,
    /// Of what.
    pub currency: AssetId,
    /// Out of this account.
    pub from: AccountId,
    /// Into this one.
    pub to: AccountId,
}

/// The event of a move.
#[must_use]
pub fn moved(book: &Book, form: Moved) -> Event {
    let leaves = Posting::moved(form.from, form.currency.clone(), -form.amount);
    let arrives = Posting::moved(form.to, form.currency, form.amount);
    Event {
        kind: EventKind::Happened,
        on: form.on,
        postings: vec![leaves, arrives],
        ..before(book, &form.event)
    }
}
