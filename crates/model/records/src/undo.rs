/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:14:02.563914
+ Revised: 	2026/12/26 21:10:18.022041
*/

//! Taking things back.

use crate::things::{deleted_asset, movements_of};
use trebris_ledger::{AssetKind, Book, Change, EventId, Key, Row};

/// The change that takes `change` back, for the book as it is before it.
#[must_use]
pub fn reversed(book: &Book, change: &Change) -> Change {
    let touched: Vec<Key> = change
        .put
        .iter()
        .map(Row::key)
        .chain(change.drop.iter().cloned())
        .collect();
    let before: Vec<Row> = book.rows().filter(|row| touched.contains(&row.key())).collect();
    let was_there = |key: &Key| before.iter().any(|row| row.key() == *key);
    Change {
        drop: touched.iter().filter(|key| !was_there(key)).cloned().collect(),
        put: before,
    }
}

/// Drops an event, and what it fulfilled is due again. A thing that only this event brought goes with it; `None` when a
/// loan pays for that thing.
#[must_use]
pub fn deleted_event(book: &Book, id: &EventId) -> Option<Change> {
    let event = book.events().get(id)?;
    let done = book.done().values().filter(|done| done.event == *id);
    let done = done.map(|done| Key::Done(done.recurring.clone(), done.due_on));
    let mut change = done.fold(Change::drop(Key::Event(id.clone())), Change::without);
    let assets = event
        .postings
        .iter()
        .filter_map(|posting| book.assets().get(&posting.asset));
    for asset in assets.filter(|asset| asset.kind != AssetKind::Currency) {
        if movements_of(book, &asset.id).len() == 1 {
            let with_it = deleted_asset(book, &asset.id)?;
            let keys = with_it.drop.into_iter().filter(|key| *key != Key::Event(id.clone()));
            change = keys.fold(change, Change::without);
        }
    }
    Some(change)
}
