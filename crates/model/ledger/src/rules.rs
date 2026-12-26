/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.568749
+ Revised: 	2026/12/26 21:10:15.365631
*/

//! The rules of `docs/data-model.md`. [`check`] looks at the book as it would be after a change: at the rows put, and
//! at every row that uses one put or dropped.

mod events;
mod held;
mod uses;

use crate::{AssetId, Book, Change, Goal, Key, Place, Recurring, Row};
use std::collections::BTreeSet;

/// A rule a change would break.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Broken {
    /// A name is empty.
    #[error("it needs a name")]
    NoName,
    /// Another one of its kind has the name.
    #[error("the name {0} is taken")]
    NameTaken(String),
    /// Something it needs isn't there, or is being dropped while still used.
    #[error("{0:?} is needed")]
    Missing(Key),
    /// An event without postings.
    #[error("an event needs an amount")]
    NoPostings,
    /// A posting of nothing.
    #[error("an amount can't be zero")]
    ZeroAmount,
    /// An amount finer than the asset's smallest step.
    #[error("too many decimals for {0}")]
    TooManyDecimals(AssetId),
    /// What moves between accounts doesn't add up to nothing.
    #[error("what leaves and what arrives differ in {0}")]
    MovesDontAddUp(AssetId),
    /// An exchange that only takes or only gives, or gives back what it took.
    #[error("exchange {0} needs one thing out and another in")]
    OneSidedExchange(u8),
    /// An opening or a correction with a category or an exchange, or something else with a price paid long ago.
    #[error("only what was there at the opening has an old cost, and it has no category")]
    NotAnOpening,
    /// A price or a cost of nothing or less.
    #[error("a price has to be above zero")]
    PriceNotPositive,
    /// The price of an asset in itself.
    #[error("{0} has no price in itself")]
    PriceInItself(AssetId),
    /// A category under itself, or under one that is under another.
    #[error("categories have two levels")]
    CategoryTooDeep,
    /// Terms on an account that is no loan, or a loan without them.
    #[error("a loan has terms, and nothing else does")]
    LoanTerms,
    /// An end before its beginning.
    #[error("it ends before it begins")]
    EndsBeforeItBegins,
    /// A figure that makes no sense where it is.
    #[error("the figure for {0} makes no sense")]
    Senseless(&'static str),
    /// Another asset has this ISIN, contract or certificate.
    #[error("{0} already has that number")]
    SameThing(AssetId),
    /// One event for two due dates.
    #[error("that event already fulfils another date")]
    FulfilledTwice,
    /// More of a thing would have gone than there was.
    #[error("there isn't as much of {0}")]
    MoreThanThereWas(AssetId),
    /// It could not be written down.
    #[error("the change can't be written")]
    Unwritable,
}

/// What `change` broke in `after`, the book with it applied.
pub(crate) fn check(after: &Book, change: &Change) -> Vec<Broken> {
    let mut broken = Vec::new();
    let mut checked = BTreeSet::new();
    for row in &change.put {
        checked.insert(row.key());
        check_row(after, row, &mut broken);
    }
    let touched: BTreeSet<Key> = change.drop.iter().cloned().chain(checked.iter().cloned()).collect();
    for row in after.rows().filter(|row| !checked.contains(&row.key())) {
        if uses::uses(&row).iter().any(|key| touched.contains(key)) {
            check_row(after, &row, &mut broken);
        }
    }
    if touched.iter().any(|key| matches!(key, Key::Event(_))) {
        events::things_last(after, &mut broken);
    }
    let mut seen = Vec::new();
    broken.retain(|rule| {
        !seen.contains(rule) && {
            seen.push(rule.clone());
            true
        }
    });
    broken
}

fn check_row(book: &Book, row: &Row, broken: &mut Vec<Broken>) {
    let missing = uses::uses(row).into_iter().filter(|key| !uses::has(book, key));
    broken.extend(missing.map(Broken::Missing));
    match row {
        Row::Account(row) => held::account(row, broken),
        Row::Asset(row) => held::asset(book, row, broken),
        Row::Event(row) => events::event(book, row, broken),
        Row::Category(row) => category(book, row, broken),
        Row::Tag(row) => {
            let others = book.tags().values().filter(|tag| tag.id != row.id);
            name_is_free(&row.name, others.map(|tag| tag.name.as_str()), broken);
        }
        Row::Party(row) => {
            let others = book.parties().values().filter(|party| party.id != row.id);
            name_is_free(&row.name, others.map(|party| party.name.as_str()), broken);
        }
        Row::Price(row) => held::price(row, broken),
        Row::Estimate(row) => {
            let is_wild = row.yearly_percent.abs() > crate::Decimal::ONE_THOUSAND;
            broken.extend(is_wild.then_some(Broken::Senseless("yearly_percent")));
        }
        Row::Recurring(row) => recurring(book, row, broken),
        Row::Done(row) => {
            let same = book.done().values().filter(|done| done.event == row.event).count();
            broken.extend((same > 1).then_some(Broken::FulfilledTwice));
        }
        Row::Goal(row) => goal(row, broken),
    }
}

fn named(name: &str, broken: &mut Vec<Broken>) {
    broken.extend(name.trim().is_empty().then_some(Broken::NoName));
}

fn name_is_free<'a>(name: &str, mut others: impl Iterator<Item = &'a str>, broken: &mut Vec<Broken>) {
    named(name, broken);
    let same = |other: &str| other.trim().to_lowercase() == name.trim().to_lowercase();
    if others.any(same) {
        broken.push(Broken::NameTaken(name.trim().to_owned()));
    }
}

fn category(book: &Book, row: &crate::Category, broken: &mut Vec<Broken>) {
    let siblings = book
        .categories()
        .values()
        .filter(|other| other.id != row.id && other.place == row.place);
    name_is_free(&row.name, siblings.map(|other| other.name.as_str()), broken);
    let Place::Under(parent) = &row.place else { return };
    let under_another = book
        .categories()
        .get(parent)
        .is_some_and(|parent| matches!(parent.place, Place::Under(_)));
    broken.extend((*parent == row.id || under_another).then_some(Broken::CategoryTooDeep));
}

fn recurring(book: &Book, row: &Recurring, broken: &mut Vec<Broken>) {
    named(&row.name, broken);
    broken.extend((row.every == 0).then_some(Broken::Senseless("every")));
    broken.extend(row.amounts.is_empty().then_some(Broken::NoPostings));
    broken.extend(
        row.ends_on
            .is_some_and(|end| end < row.first_due_on)
            .then_some(Broken::EndsBeforeItBegins),
    );
    for amount in row.amounts.values() {
        events::amount(book, &row.asset, *amount, broken);
    }
}

fn goal(row: &Goal, broken: &mut Vec<Broken>) {
    named(&row.name, broken);
    broken.extend((row.target <= crate::Decimal::ZERO).then_some(Broken::Senseless("target")));
}
