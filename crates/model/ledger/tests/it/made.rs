/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:24:50.279341
+ Revised: 	2026/12/26 19:24:50.279341
*/

//! A small book to break.

use std::collections::{BTreeMap, BTreeSet};
use trebris_ledger::{
    Account, AccountId, AccountKind, Asset, AssetId, AssetKind, Book, Broken, Category, CategoryId, Change, Date,
    Decimal, Event, EventId, EventKind, FlowKind, Loan, Place, Posting, Property, PropertyUse, Repayment, Tag, TagId,
};

pub fn day(text: &str) -> Date {
    text.parse().expect("a date")
}

pub fn dec(text: &str) -> Decimal {
    text.parse().expect("a number")
}

pub fn asset(id: &str, decimals: u8, kind: AssetKind) -> Asset {
    Asset {
        id: AssetId::new(id),
        name: id.into(),
        symbol: String::new(),
        decimals,
        archived_on: None,
        kind,
        tags: BTreeSet::new(),
    }
}

pub fn account(id: &str, kind: AccountKind) -> Account {
    Account {
        id: AccountId::new(id),
        kind,
        name: id.into(),
        note: String::new(),
        opened_on: None,
        archived_on: None,
        loan: None,
        tags: BTreeSet::new(),
    }
}

pub fn mortgage() -> Account {
    let terms = Loan {
        repayment: Repayment::Level,
        starts_on: day("2021-10-01"),
        ends_on: day("2051-10-01"),
        payment_day: 1,
        rates: BTreeMap::from([(day("2021-10-01"), dec("2.1"))]),
        pays_for: BTreeSet::from([AssetId::new("flat")]),
    };
    Account {
        loan: Some(terms),
        ..account("mortgage", AccountKind::Loan)
    }
}

pub fn category(id: &str, place: Place) -> Category {
    Category {
        id: CategoryId::new(id),
        name: id.into(),
        icon: String::new(),
        place,
    }
}

pub fn tag(id: &str, name: &str) -> Tag {
    Tag {
        id: TagId::new(id),
        name: name.into(),
    }
}

pub fn event(id: &str, postings: Vec<Posting>) -> Event {
    Event {
        id: EventId::new(id),
        kind: EventKind::Happened,
        on: day("2026-08-10"),
        at: None,
        title: String::new(),
        note: String::new(),
        party: None,
        ttsn_seconds: None,
        tags: BTreeSet::new(),
        postings,
    }
}

pub fn moved(account: &str, asset: &str, amount: &str) -> Posting {
    Posting::moved(AccountId::new(account), AssetId::new(asset), dec(amount))
}

pub fn home() -> AssetKind {
    AssetKind::Property(Property {
        address: String::new(),
        used_as: PropertyUse::Home,
        area_m2: None,
    })
}

/// Two bank accounts, a wallet of things, a mortgaged flat, euros and dollars, and Transport with its Train.
pub fn book() -> Book {
    let mut book = Book::default();
    let start = Change::put(asset("EUR", 2, AssetKind::Currency))
        .and(asset("USD", 2, AssetKind::Currency))
        .and(asset("AU", 4, AssetKind::Metal))
        .and(asset("flat", 6, home()))
        .and(account("bank", AccountKind::Bank))
        .and(account("online", AccountKind::Bank))
        .and(account("things", AccountKind::Things))
        .and(mortgage())
        .and(category("transport", Place::Top(FlowKind::Spending)))
        .and(category("train", Place::Under(CategoryId::new("transport"))))
        .and(tag("paris", "Paris 2026"));
    book.accept(start, 1_000, "pc").expect("a sound start");
    book
}

/// What `change` breaks in the small book.
pub fn broken(change: &Change) -> Vec<Broken> {
    book().check(change)
}

/// The postings of the design's flat: 36,000 of one's own and 144,000 borrowed.
pub fn purchase() -> Vec<Posting> {
    vec![
        moved("bank", "EUR", "-36000").exchanged(1),
        moved("mortgage", "EUR", "-144000").exchanged(1),
        moved("things", "flat", "1").exchanged(1),
    ]
}
