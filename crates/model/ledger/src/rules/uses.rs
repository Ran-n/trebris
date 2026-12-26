/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.771918
+ Revised: 	2026/12/26 19:38:39.294670
*/

//! Which rows a row can't be without.

use crate::{AssetKind, Book, GoalKind, Key, Place, Posting, Recurring, Row, TagId};
use std::collections::BTreeSet;

/// The names of the rows `row` needs.
pub(super) fn uses(row: &Row) -> Vec<Key> {
    match row {
        Row::Account(row) => {
            let paid = row.loan.iter().flat_map(|loan| &loan.pays_for).cloned();
            paid.map(Key::Asset).chain(tags(&row.tags)).collect()
        }
        Row::Asset(row) => made_of(&row.kind).into_iter().chain(tags(&row.tags)).collect(),
        Row::Event(row) => {
            let around = tags(&row.tags).chain(row.party.clone().map(Key::Party));
            around.chain(row.postings.iter().flat_map(posting)).collect()
        }
        Row::Category(row) => match &row.place {
            Place::Top(_) => Vec::new(),
            Place::Under(parent) => vec![Key::Category(parent.clone())],
        },
        Row::Tag(_) | Row::Party(_) => Vec::new(),
        Row::Price(row) => vec![Key::Asset(row.asset.clone()), Key::Asset(row.in_asset.clone())],
        Row::Estimate(row) => vec![Key::Asset(row.asset.clone())],
        Row::Recurring(row) => recurring(row),
        Row::Done(row) => vec![Key::Recurring(row.recurring.clone()), Key::Event(row.event.clone())],
        Row::Goal(row) => match &row.kind {
            GoalKind::Saved(account) => vec![Key::Account(account.clone())],
            GoalKind::Own(asset) => vec![Key::Asset(asset.clone())],
            GoalKind::Worth | GoalKind::KeepMonthly | GoalKind::Runway => Vec::new(),
        },
    }
}

fn tags(tags: &BTreeSet<TagId>) -> impl Iterator<Item = Key> + '_ {
    tags.iter().cloned().map(Key::Tag)
}

fn made_of(kind: &AssetKind) -> Option<Key> {
    match kind {
        AssetKind::MetalItem(item) => Some(Key::Asset(item.metal.clone())),
        AssetKind::CardItem(item) => item.card.clone().map(Key::Asset),
        _ => None,
    }
}

fn recurring(row: &Recurring) -> Vec<Key> {
    let must = [
        Key::Account(row.account.clone()),
        Key::Asset(row.asset.clone()),
        Key::Category(row.category.clone()),
    ];
    let about = row.about.clone().map(Key::Asset);
    must.into_iter()
        .chain(row.party.clone().map(Key::Party))
        .chain(about)
        .collect()
}

fn posting(posting: &Posting) -> Vec<Key> {
    let must = [Key::Account(posting.account.clone()), Key::Asset(posting.asset.clone())];
    let sorted = posting.category.clone().map(Key::Category);
    let about = posting.about.clone().map(Key::Asset);
    let paid = posting.paid.as_ref().map(|paid| Key::Asset(paid.asset.clone()));
    must.into_iter().chain(sorted).chain(about).chain(paid).collect()
}

/// Whether the book has the row.
pub(super) fn has(book: &Book, key: &Key) -> bool {
    match key {
        Key::Account(id) => book.accounts().contains_key(id),
        Key::Asset(id) => book.assets().contains_key(id),
        Key::Event(id) => book.events().contains_key(id),
        Key::Category(id) => book.categories().contains_key(id),
        Key::Tag(id) => book.tags().contains_key(id),
        Key::Party(id) => book.parties().contains_key(id),
        Key::Price(asset, in_asset, source, on) => {
            let key = (asset.clone(), in_asset.clone(), source.clone(), *on);
            book.prices().contains_key(&key)
        }
        Key::Estimate(asset, from) => book.estimates().contains_key(&(asset.clone(), *from)),
        Key::Recurring(id) => book.recurring().contains_key(id),
        Key::Done(id, due_on) => book.done().contains_key(&(id.clone(), *due_on)),
        Key::Goal(id) => book.goals().contains_key(id),
    }
}
