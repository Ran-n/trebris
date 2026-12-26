/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:53:58.509815
+ Revised: 	2026/12/26 21:10:17.809936
*/

//! An event as one line to read.

use crate::money::kind_of;
use std::collections::BTreeSet;
use trebris_figures::Values;
use trebris_ledger::{
    AccountId, AccountKind, AssetId, AssetKind, Book, CategoryId, Date, Decimal, Event, EventId, EventKind, FlowKind,
    Posting, TagId,
};

/// What an event was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Money spent on a category.
    Spent(CategoryId),
    /// Money that came in for a category.
    Received(CategoryId),
    /// Money taken from the movement's account to this one.
    Moved(AccountId),
    /// What was there when it was written down: money, or a thing.
    Opening(Option<AssetId>),
    /// A balance set right.
    Corrected,
    /// This thing bought.
    Bought(AssetId),
    /// This thing sold.
    Sold(AssetId),
    /// A payment of this loan.
    LoanPaid(AccountId),
}

/// An event in one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    /// The event.
    pub event: EventId,
    /// Its day.
    pub on: Date,
    /// What the person called it; may be empty.
    pub title: String,
    /// What it was.
    pub sort: Sort,
    /// The account it is seen from.
    pub account: AccountId,
    /// In the main currency: below zero when money left, above when it came or only moved.
    pub amount: Decimal,
    /// Its tags.
    pub tags: BTreeSet<TagId>,
    /// What it cost and on what: all of a payment, the interest of a loan's. Below zero.
    pub cost: Option<(CategoryId, Decimal)>,
}

impl Movement {
    /// Whether `account` took part.
    #[must_use]
    pub fn touches(&self, account: &AccountId) -> bool {
        let other = match &self.sort {
            Sort::Moved(other) | Sort::LoanPaid(other) => Some(other),
            _ => None,
        };
        self.account == *account || other == Some(account)
    }

    /// Its category, when it has one.
    #[must_use]
    pub fn category(&self) -> Option<&CategoryId> {
        match &self.sort {
            Sort::Spent(category) | Sort::Received(category) => Some(category),
            _ => self.cost.as_ref().map(|(category, _)| category),
        }
    }
}

/// Every event as a movement, the newest first.
#[must_use]
pub fn newest_first(values: &Values) -> Vec<Movement> {
    let events = values.book().by_day();
    events
        .into_iter()
        .rev()
        .filter_map(|event| read(values, event))
        .collect()
}

/// Reads an event; `None` when it has no postings.
#[must_use]
pub fn read(values: &Values, event: &Event) -> Option<Movement> {
    let book = values.book();
    let worth = |posting: &Posting| values.of(posting.amount, &posting.asset, event.on);
    let (sort, seen) = sort(book, event)?;
    let amount: Decimal = event
        .postings
        .iter()
        .filter(|p| counts(book, &sort, p))
        .map(worth)
        .sum();
    let cost = event.postings.iter().find_map(|posting| {
        let category = posting.category.as_ref()?;
        let is_spent = kind_of(book, category) == Some(FlowKind::Spending);
        is_spent.then(|| (category.clone(), worth(posting)))
    });
    Some(Movement {
        cost,
        event: event.id.clone(),
        on: event.on,
        title: event.title.clone(),
        sort,
        account: seen.account.clone(),
        amount,
        tags: event.tags.clone(),
    })
}

/// What an event was, and the posting it is seen from.
fn sort<'a>(book: &Book, event: &'a Event) -> Option<(Sort, &'a Posting)> {
    let first = event.postings.first()?;
    let find = |wanted: &dyn Fn(&&Posting) -> bool| event.postings.iter().find(wanted);
    let thing = find(&|p| !is_money(book, &p.asset));
    match event.kind {
        EventKind::Opening => return Some((Sort::Opening(thing.map(|p| p.asset.clone())), first)),
        EventKind::Correction => return Some((Sort::Corrected, first)),
        EventKind::Happened => {}
    }
    if let Some(thing) = thing.filter(|p| p.exchange.is_some()) {
        let money = find(&|p| is_money(book, &p.asset)).unwrap_or(thing);
        let asset = thing.asset.clone();
        let is_in = thing.amount > Decimal::ZERO;
        return Some((if is_in { Sort::Bought(asset) } else { Sort::Sold(asset) }, money));
    }
    if let Some(loan) = find(&|p| is_loan(book, &p.account)) {
        let payer = find(&|p| p.account != loan.account).unwrap_or(loan);
        return Some((Sort::LoanPaid(loan.account.clone()), payer));
    }
    if let Some((posting, category)) = event.postings.iter().find_map(|p| Some((p, p.category.as_ref()?))) {
        let is_income = kind_of(book, category) == Some(FlowKind::Income);
        let sort = if is_income { Sort::Received } else { Sort::Spent };
        return Some((sort(category.clone()), posting));
    }
    let leaves = find(&|p| p.amount < Decimal::ZERO).unwrap_or(first);
    let arrives = find(&|p| p.amount > Decimal::ZERO).unwrap_or(first);
    Some((Sort::Moved(arrives.account.clone()), leaves))
}

/// Whether a posting is part of the amount a line shows.
fn counts(book: &Book, sort: &Sort, posting: &Posting) -> bool {
    match sort {
        Sort::Spent(_) | Sort::Received(_) => posting.category.is_some(),
        Sort::Moved(_) => posting.amount > Decimal::ZERO,
        Sort::Bought(_) | Sort::Sold(_) => is_money(book, &posting.asset),
        Sort::LoanPaid(loan) => posting.account != *loan,
        Sort::Opening(_) | Sort::Corrected => true,
    }
}

fn is_money(book: &Book, asset: &AssetId) -> bool {
    book.assets()
        .get(asset)
        .is_some_and(|asset| asset.kind == AssetKind::Currency)
}

fn is_loan(book: &Book, account: &AccountId) -> bool {
    book.accounts()
        .get(account)
        .is_some_and(|account| account.kind == AccountKind::Loan)
}
