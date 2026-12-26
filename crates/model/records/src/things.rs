/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:00.932475
+ Revised: 	2026/12/26 21:10:17.968557
*/

//! Things: buying, selling and pricing them.

use crate::accounts::{account, event};
use trebris_ledger::{
    Account, AccountId, AccountKind, Asset, AssetId, AssetKind, BY_HAND, Book, Change, Date, Decimal, Event, EventId,
    EventKind, Key, MetalForm, MetalItem, Paid, Posting, Price,
};

/// The most decimals a price keeps.
const PRICE_DECIMALS: u32 = 12;

/// How a thing was paid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payment {
    /// Now, from this account.
    From(AccountId),
    /// Before the ledger began: the money left long ago.
    LongAgo,
}

/// Something bought, or already there, as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bought {
    /// The event.
    pub event: EventId,
    /// The day.
    pub on: Date,
    /// What.
    pub asset: AssetId,
    /// How many.
    pub amount: Decimal,
    /// Where it is kept.
    pub kept_in: AccountId,
    /// How it was paid.
    pub payment: Payment,
    /// What all of it cost, when it is known.
    pub cost: Option<(Decimal, AssetId)>,
}

/// The event of buying something, or of writing down that it was there. A gift has no cost, and so it only appears.
#[must_use]
pub fn bought(form: Bought) -> Event {
    let arrives = Posting::moved(form.kept_in, form.asset, form.amount);
    let (kind, postings) = match (form.payment, form.cost) {
        (Payment::From(account), Some((cost, currency))) if !cost.is_zero() => {
            let leaves = Posting::moved(account, currency, -cost).exchanged(0);
            (EventKind::Happened, vec![leaves, arrives.exchanged(0)])
        }
        (_, cost) => {
            let paid = cost.map(|(amount, asset)| Paid {
                amount,
                asset,
                on: None,
            });
            (EventKind::Opening, vec![Posting { paid, ..arrives }])
        }
    };
    Event {
        postings,
        ..event(form.event.as_str(), kind, form.on)
    }
}

/// Something sold, as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sold {
    /// The event.
    pub event: EventId,
    /// The day.
    pub on: Date,
    /// What.
    pub asset: AssetId,
    /// How many.
    pub amount: Decimal,
    /// What it brought.
    pub got: (Decimal, AssetId),
    /// Into which account.
    pub into: AccountId,
}

/// The event of selling something, out of the accounts that hold it. `None` when there isn't as much.
#[must_use]
pub fn sold(book: &Book, form: Sold) -> Option<Event> {
    let mut left = form.amount;
    let mut postings = Vec::new();
    for ((account, asset), held) in trebris_figures::balances(book, form.on) {
        let part = held.min(left);
        if asset == form.asset && part > Decimal::ZERO {
            postings.push(Posting::moved(account, asset, -part).exchanged(0));
            left -= part;
        }
    }
    if !left.is_zero() || postings.is_empty() {
        return None;
    }
    let (got, currency) = form.got;
    postings.push(Posting::moved(form.into, currency, got).exchanged(0));
    Some(Event {
        postings,
        ..event(form.event.as_str(), EventKind::Happened, form.on)
    })
}

/// A thing of the group `kind`.
#[must_use]
pub fn thing(id: &str, name: &str, kind: AssetKind) -> Asset {
    let decimals = match kind {
        AssetKind::Property(_) | AssetKind::Vehicle(_) | AssetKind::CardItem(_) | AssetKind::MetalItem(_) => 0,
        AssetKind::Coin(_) => 18,
        _ => 8,
    };
    Asset {
        id: AssetId::new(id),
        name: name.trim().to_owned(),
        symbol: String::new(),
        decimals,
        archived_on: None,
        kind,
        tags: [].into(),
    }
}

/// A metal: one unit is a gram of it, pure.
#[must_use]
pub fn metal(id: &str, name: &str) -> Asset {
    thing(id, name, AssetKind::Metal)
}

/// A piece of metal, as it was filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Of what.
    pub metal: AssetId,
    /// What one weighs.
    pub weight_g: Decimal,
    /// How pure it is, 0.999.
    pub purity: Decimal,
    /// Whether somebody certified it: raw metal sells for less than its market price.
    pub is_certified: bool,
}

/// What a certified piece and a raw one fetch, in percent of the market's price.
const CERTIFIED: i64 = 100;
const RAW: i64 = 85;

/// The kind of asset a piece of metal is.
#[must_use]
pub fn piece(form: Piece) -> AssetKind {
    AssetKind::MetalItem(MetalItem {
        metal: form.metal,
        form: if form.is_certified {
            MetalForm::Bar
        } else {
            MetalForm::Raw
        },
        weight_g: form.weight_g,
        purity: form.purity,
        certifier: String::new(),
        certificate_no: String::new(),
        market_percent: Decimal::from(if form.is_certified { CERTIFIED } else { RAW }),
    })
}

/// A price typed by hand: `amount` of `asset` is worth `worth` on `on`. `None` when that says no price.
#[must_use]
pub fn price(asset: &AssetId, on: Date, amount: Decimal, worth: (Decimal, AssetId)) -> Option<Price> {
    let (worth, in_asset) = worth;
    let one = worth.checked_div(amount)?.round_dp(PRICE_DECIMALS);
    (one > Decimal::ZERO).then(|| Price {
        asset: asset.clone(),
        in_asset,
        source: BY_HAND.to_owned(),
        on,
        price: one,
    })
}

/// Where a thing of this kind is kept when nobody says: the first account for it, or a new one called `name`.
#[must_use]
pub fn things_account(book: &Book, kind: &AssetKind, new: (&str, &str)) -> (Account, bool) {
    let wanted = match kind {
        AssetKind::Share(_) => AccountKind::Broker,
        AssetKind::Coin(_) => AccountKind::Wallet,
        _ => AccountKind::Things,
    };
    let open = |account: &&Account| account.kind == wanted && account.archived_on.is_none();
    match book.accounts().values().find(open) {
        Some(account) => (account.clone(), false),
        None => (account(new.0, wanted, new.1), true),
    }
}

/// The events a thing takes part in, except those that are only about it.
#[must_use]
pub fn movements_of<'a>(book: &'a Book, asset: &AssetId) -> Vec<&'a Event> {
    let mut events = book.by_day();
    events.retain(|event| event.postings.iter().any(|posting| posting.asset == *asset));
    events
}

/// Drops a thing with its prices, the events that brought it or took it, and what was only for it. `None` while a loan
/// still pays for it.
#[must_use]
pub fn deleted_asset(book: &Book, asset: &AssetId) -> Option<Change> {
    let pays = |account: &Account| account.loan.as_ref().is_some_and(|loan| loan.pays_for.contains(asset));
    if book.accounts().values().any(pays) {
        return None;
    }
    let events = movements_of(book, asset)
        .into_iter()
        .map(|event| Key::Event(event.id.clone()));
    let prices = book.prices().values().filter(|price| price.asset == *asset);
    let prices = prices.map(|p| Key::Price(p.asset.clone(), p.in_asset.clone(), p.source.clone(), p.on));
    let estimates = book.estimates().keys().filter(|(of, _)| of == asset);
    let estimates = estimates.map(|(of, from)| Key::Estimate(of.clone(), *from));
    let goals = book
        .goals()
        .values()
        .filter(|goal| goal.kind == trebris_ledger::GoalKind::Own(asset.clone()));
    let goals = goals.map(|goal| Key::Goal(goal.id.clone()));
    let all = events.chain(prices).chain(estimates).chain(goals);
    Some(all.fold(Change::drop(Key::Asset(asset.clone())), Change::without))
}
