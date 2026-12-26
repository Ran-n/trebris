/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.657554
+ Revised: 	2026/12/26 21:10:15.151561
*/

//! What is held, what is owed and what it is all worth.

use crate::{Class, Cost, Values, costs, ratio};
use std::collections::BTreeMap;
use trebris_ledger::{AccountId, AccountKind, AssetId, Book, Date, Decimal};

/// How much of each asset each account holds.
pub type Balances = BTreeMap<(AccountId, AssetId), Decimal>;

/// What each account held at the end of `on`.
#[must_use]
pub fn balances(book: &Book, on: Date) -> Balances {
    let mut held = Balances::new();
    for posting in book
        .events()
        .values()
        .filter(|event| event.on <= on)
        .flat_map(|event| &event.postings)
    {
        *held
            .entry((posting.account.clone(), posting.asset.clone()))
            .or_default() += posting.amount;
    }
    held.retain(|_, amount| !amount.is_zero());
    held
}

/// How much of `asset` there is on `on`, in all accounts.
#[must_use]
pub fn held(book: &Book, asset: &AssetId, on: Date) -> Decimal {
    let held = balances(book, on);
    held.iter()
        .filter(|((_, of), _)| of == asset)
        .map(|(_, amount)| *amount)
        .sum()
}

/// What a person was worth at the end of a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The day.
    pub on: Date,
    /// Everything owned.
    pub owned: Decimal,
    /// Everything owed, above zero.
    pub owed: Decimal,
    /// What each group is worth once what is owed for it is taken off.
    pub classes: BTreeMap<Class, Decimal>,
}

impl Standing {
    /// Owned minus owed.
    #[must_use]
    pub fn worth(&self) -> Decimal {
        self.owned - self.owed
    }
}

/// The standing at the end of each of `days`, which go forward.
#[must_use]
pub fn standings(values: &Values, days: &[Date]) -> Vec<Standing> {
    let events = values.book().by_day();
    let mut events = events.into_iter().peekable();
    let mut held = Balances::new();
    let mut standings = Vec::with_capacity(days.len());
    for &on in days {
        while let Some(event) = events.next_if(|event| event.on <= on) {
            for posting in &event.postings {
                *held
                    .entry((posting.account.clone(), posting.asset.clone()))
                    .or_default() += posting.amount;
            }
        }
        standings.push(standing(values, &held, on));
    }
    standings
}

fn standing(values: &Values, held: &Balances, on: Date) -> Standing {
    let mut standing = Standing {
        on,
        owned: Decimal::ZERO,
        owed: Decimal::ZERO,
        classes: BTreeMap::new(),
    };
    for ((account, asset), amount) in held {
        let worth = values.of(*amount, asset, on);
        if worth.is_sign_negative() {
            standing.owed -= worth;
        } else {
            standing.owned += worth;
        }
        let class = owed_for(values.book(), account).or_else(|| class(values.book(), asset));
        *standing.classes.entry(class.unwrap_or(Class::Other)).or_default() += worth;
    }
    standing.classes.retain(|_, worth| !worth.is_zero());
    standing
}

/// The group of what a loan pays for: a mortgage is taken off property, not off money.
fn owed_for(book: &Book, account: &AccountId) -> Option<Class> {
    let loan = book.accounts().get(account)?.loan.as_ref()?;
    class(book, loan.pays_for.first()?)
}

pub(crate) fn class(book: &Book, asset: &AssetId) -> Option<Class> {
    book.assets().get(asset).map(|asset| Class::of(&asset.kind))
}

/// Everything held of one asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holding {
    /// The asset.
    pub asset: AssetId,
    /// Its group.
    pub class: Class,
    /// How much of it.
    pub amount: Decimal,
    /// What one is worth, when it is known.
    pub one: Option<Decimal>,
    /// What all of it is worth.
    pub worth: Decimal,
    /// What was paid for what is still held.
    pub cost: Cost,
}

/// Everything held on `on` that isn't money, the most valuable first.
#[must_use]
pub fn holdings(values: &Values, on: Date) -> Vec<Holding> {
    let mut amounts: BTreeMap<AssetId, Decimal> = BTreeMap::new();
    for ((_, asset), amount) in balances(values.book(), on) {
        *amounts.entry(asset).or_default() += amount;
    }
    let mut costs = costs(values, on);
    let held = amounts.into_iter().filter_map(|(asset, amount)| {
        let class = class(values.book(), &asset)?;
        (class != Class::Money && !amount.is_zero()).then(|| Holding {
            class,
            amount,
            one: values.one(&asset, on),
            worth: values.of(amount, &asset, on),
            cost: costs.remove(&asset).unwrap_or_default(),
            asset,
        })
    });
    let mut held: Vec<_> = held.collect();
    held.sort_by(|a, b| b.worth.cmp(&a.worth).then_with(|| a.asset.cmp(&b.asset)));
    held
}

/// The part of `asset` that is the person's own on `on`, once the loans that pay for it are taken off: 0.41.
#[must_use]
pub fn own_part(values: &Values, asset: &AssetId, on: Date) -> Option<Decimal> {
    let held = balances(values.book(), on);
    let amount: Decimal = held
        .iter()
        .filter(|((_, held), _)| held == asset)
        .map(|(_, amount)| *amount)
        .sum();
    let worth = values.of(amount, asset, on);
    let owed: Decimal = loans_of(values.book(), asset)
        .flat_map(|loan| held.iter().filter(move |((account, _), _)| *account == loan))
        .map(|((_, asset), amount)| values.of(*amount, asset, on))
        .sum();
    ratio(worth + owed, worth)
}

/// The loans that pay for `asset`.
fn loans_of<'a>(book: &'a Book, asset: &'a AssetId) -> impl Iterator<Item = AccountId> + 'a {
    let loans = book
        .accounts()
        .values()
        .filter(|account| account.kind == AccountKind::Loan);
    let pays = move |account: &&trebris_ledger::Account| {
        account.loan.as_ref().is_some_and(|loan| loan.pays_for.contains(asset))
    };
    loans.filter(pays).map(|account| account.id.clone())
}
