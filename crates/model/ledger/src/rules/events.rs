/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.612096
+ Revised: 	2026/12/26 21:10:15.426707
*/

//! What an event's postings have to add up to.

use super::Broken;
use crate::{AssetId, AssetKind, Book, Date, Decimal, Event, EventKind, Posting};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn event(book: &Book, row: &Event, broken: &mut Vec<Broken>) {
    broken.extend(row.postings.is_empty().then_some(Broken::NoPostings));
    for posting in &row.postings {
        amount(book, &posting.asset, posting.amount, broken);
        cost(row.kind, posting, broken);
    }
    if row.kind == EventKind::Happened {
        moves(&row.postings, broken);
        exchanges(&row.postings, broken);
    }
}

/// No day ends with less than nothing of a thing: money can be owed, a share or a flat can't.
pub(super) fn things_last(book: &Book, broken: &mut Vec<Broken>) {
    let is_thing = |asset: &AssetId| {
        let kind = book.assets().get(asset).map(|asset| &asset.kind);
        kind.is_some_and(|kind| *kind != AssetKind::Currency)
    };
    let mut held: BTreeMap<&AssetId, BTreeMap<Date, Decimal>> = BTreeMap::new();
    for event in book.events().values() {
        for posting in event.postings.iter().filter(|posting| is_thing(&posting.asset)) {
            *held.entry(&posting.asset).or_default().entry(event.on).or_default() += posting.amount;
        }
    }
    for (asset, days) in held {
        let mut left = Decimal::ZERO;
        let is_short = days.values().any(|moved| {
            left += moved;
            left < Decimal::ZERO
        });
        broken.extend(is_short.then(|| Broken::MoreThanThereWas(asset.clone())));
    }
}

/// The largest amount or price there is, so that no sum or product of them is too big to work out.
const MOST: i64 = 1_000_000_000_000;

/// Whether a figure is too large to be one.
pub(super) fn is_too_much(amount: Decimal) -> bool {
    amount.abs() > Decimal::from(MOST)
}

/// An amount is never nothing, and never finer than the asset's smallest step.
pub(super) fn amount(book: &Book, asset: &AssetId, amount: Decimal, broken: &mut Vec<Broken>) {
    broken.extend(amount.is_zero().then_some(Broken::ZeroAmount));
    broken.extend(is_too_much(amount).then_some(Broken::Senseless("amount")));
    let decimals = book.assets().get(asset).map(|asset| u32::from(asset.decimals));
    if decimals.is_some_and(|most| amount.normalize().scale() > most) {
        broken.push(Broken::TooManyDecimals(asset.clone()));
    }
}

fn cost(kind: EventKind, posting: &Posting, broken: &mut Vec<Broken>) {
    let is_plain = posting.category.is_none() && posting.exchange.is_none();
    let fits = match kind {
        EventKind::Happened => posting.paid.is_none(),
        EventKind::Opening => is_plain,
        EventKind::Correction => is_plain && posting.paid.is_none(),
    };
    broken.extend((!fits).then_some(Broken::NotAnOpening));
    let Some(paid) = &posting.paid else { return };
    broken.extend(is_too_much(paid.amount).then_some(Broken::Senseless("amount")));
    broken.extend((paid.amount < Decimal::ZERO).then_some(Broken::PriceNotPositive));
    broken.extend((paid.asset == posting.asset).then(|| Broken::PriceInItself(paid.asset.clone())));
}

/// What moves between accounts leaves one as it reaches another.
fn moves(postings: &[Posting], broken: &mut Vec<Broken>) {
    let mut sums: BTreeMap<&AssetId, Decimal> = BTreeMap::new();
    for posting in postings.iter().filter(|p| p.category.is_none() && p.exchange.is_none()) {
        *sums.entry(&posting.asset).or_default() += posting.amount;
    }
    let off = sums.into_iter().filter(|(_, sum)| !sum.is_zero());
    broken.extend(off.map(|(asset, _)| Broken::MovesDontAddUp(asset.clone())));
}

/// An exchange takes one thing and gives another.
fn exchanges(postings: &[Posting], broken: &mut Vec<Broken>) {
    let numbers: BTreeSet<u8> = postings.iter().filter_map(|posting| posting.exchange).collect();
    for number in numbers {
        let legs = || postings.iter().filter(move |posting| posting.exchange == Some(number));
        let gone: BTreeSet<_> = legs()
            .filter(|leg| leg.amount < Decimal::ZERO)
            .map(|leg| &leg.asset)
            .collect();
        let mut come = legs().filter(|leg| leg.amount > Decimal::ZERO).map(|leg| &leg.asset);
        let is_whole = come.any(|asset| gone.iter().any(|other| *other != asset));
        broken.extend((!is_whole).then_some(Broken::OneSidedExchange(number)));
    }
}
