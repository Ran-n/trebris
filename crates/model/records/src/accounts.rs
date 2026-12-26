/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:52.119749
+ Revised: 	2026/12/26 21:10:17.556482
*/

//! Accounts and what is in them.

use trebris_figures::balances;
use trebris_ledger::{
    Account, AccountId, AccountKind, AssetId, AssetKind, Book, Change, Date, Decimal, Event, EventId, EventKind, Key,
    Posting,
};

/// A plain account.
#[must_use]
pub fn account(id: &str, kind: AccountKind, name: &str) -> Account {
    Account {
        id: AccountId::new(id),
        kind,
        name: name.trim().to_owned(),
        note: String::new(),
        opened_on: None,
        archived_on: None,
        loan: None,
        tags: [].into(),
    }
}

/// Whether an account of this kind is for money, and not for things.
#[must_use]
pub fn holds_money(kind: AccountKind) -> bool {
    matches!(
        kind,
        AccountKind::Bank | AccountKind::Savings | AccountKind::Cash | AccountKind::CreditCard
    )
}

pub(crate) fn event(id: &str, kind: EventKind, on: Date) -> Event {
    Event {
        id: EventId::new(id),
        kind,
        on,
        at: None,
        title: String::new(),
        note: String::new(),
        party: None,
        ttsn_seconds: None,
        tags: [].into(),
        postings: Vec::new(),
    }
}

/// What was in an account when it was written down. `held` says where, of what and how much.
#[must_use]
pub fn opened(id: &str, on: Date, held: (AccountId, AssetId, Decimal)) -> Event {
    let (account, asset, amount) = held;
    Event {
        postings: vec![Posting::moved(account, asset, amount)],
        ..event(id, EventKind::Opening, on)
    }
}

/// How much of `asset` is in `account` on `on`.
#[must_use]
pub fn balance_of(book: &Book, account: &AccountId, asset: &AssetId, on: Date) -> Decimal {
    let key = (account.clone(), asset.clone());
    balances(book, on).get(&key).copied().unwrap_or_default()
}

/// Sets the balance right from `on`: `held` says where, of what and how much there really is. `None` when it was right.
#[must_use]
pub fn corrected(book: &Book, id: &str, on: Date, held: (AccountId, AssetId, Decimal)) -> Option<Event> {
    let (account, asset, there_is) = held;
    let off = there_is - balance_of(book, &account, &asset, on);
    (!off.is_zero()).then(|| Event {
        postings: vec![Posting::moved(account, asset, off)],
        ..event(id, EventKind::Correction, on)
    })
}

/// Whether nothing but money at its opening and corrections ever touched the account, so that it can go without a
/// trace. Where things are kept, it can't: they would go with it.
#[must_use]
pub fn is_unused(book: &Book, account: &AccountId) -> bool {
    let is_money = |asset: &AssetId| {
        let asset = book.assets().get(asset);
        asset.is_some_and(|asset| asset.kind == AssetKind::Currency)
    };
    let is_own = |event: &Event| {
        event.kind != EventKind::Happened && event.postings.iter().all(|posting| is_money(&posting.asset))
    };
    let repeats = book.recurring().values().any(|row| row.account == *account);
    !repeats && touching(book, account).all(is_own)
}

/// Drops an unused account with its opening.
#[must_use]
pub fn deleted_account(book: &Book, account: &AccountId) -> Change {
    let events = touching(book, account).map(|event| Key::Event(event.id.clone()));
    events.fold(Change::drop(Key::Account(account.clone())), Change::without)
}

fn touching<'a>(book: &'a Book, account: &'a AccountId) -> impl Iterator<Item = &'a Event> {
    let on_it = move |event: &&Event| event.postings.iter().any(|posting| posting.account == *account);
    book.events().values().filter(on_it)
}
