/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.414506
+ Revised: 	2026/12/26 19:35:42.414506
*/

//! What was paid for what is still held. When part of a holding goes, the oldest units go first.

use crate::Class;
use crate::Values;
use crate::worth::class;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use trebris_ledger::{AssetId, Date, Decimal, Event, Posting};

/// What a holding cost.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    /// For all that is still held.
    pub paid: Decimal,
    /// When the oldest part of it came.
    pub since: Option<Date>,
}

struct Lot {
    amount: Decimal,
    paid: Decimal,
    on: Date,
}

/// The cost of each asset held on `on`, money aside.
#[must_use]
pub fn costs(values: &Values, on: Date) -> BTreeMap<AssetId, Cost> {
    let mut lots: BTreeMap<&AssetId, VecDeque<Lot>> = BTreeMap::new();
    let events = values.book().by_day();
    for event in events.into_iter().filter(|event| event.on <= on) {
        let mut changes: BTreeMap<&AssetId, (Decimal, Decimal, Date)> = BTreeMap::new();
        for posting in event
            .postings
            .iter()
            .filter(|p| class(values.book(), &p.asset) != Some(Class::Money))
        {
            let (paid, on) = paid_for(values, event, posting);
            let change = changes
                .entry(&posting.asset)
                .or_insert((Decimal::ZERO, Decimal::ZERO, on));
            change.0 += posting.amount;
            change.1 += paid;
        }
        for (asset, (amount, paid, on)) in changes {
            let lots = lots.entry(asset).or_default();
            if amount > Decimal::ZERO {
                lots.push_back(Lot { amount, paid, on });
            } else {
                take(lots, -amount);
            }
        }
    }
    let summed = lots
        .into_iter()
        .filter(|(_, lots)| !lots.is_empty())
        .map(|(asset, lots)| {
            let cost = Cost {
                paid: lots.iter().map(|lot| lot.paid).sum(),
                since: lots.iter().map(|lot| lot.on).min(),
            };
            (asset.clone(), cost)
        });
    summed.collect()
}

/// What a posting that brought something in cost, and when that was. What moved between accounts cost nothing.
fn paid_for(values: &Values, event: &Event, posting: &Posting) -> (Decimal, Date) {
    if let Some(paid) = &posting.paid {
        let on = paid.on.unwrap_or(event.on);
        return (values.of(paid.amount, &paid.asset, on), on);
    }
    let Some(number) = posting.exchange else {
        // a present or a prize cost nothing; what was there at the opening without a price is taken at its value then
        let is_opening = event.kind == trebris_ledger::EventKind::Opening;
        let worth = values.of(posting.amount, &posting.asset, event.on);
        return (if is_opening { worth } else { Decimal::ZERO }, event.on);
    };
    if posting.amount <= Decimal::ZERO {
        return (Decimal::ZERO, event.on);
    }
    let legs = || {
        event
            .postings
            .iter()
            .filter(move |leg| leg.exchange == Some(number) && leg.category.is_none())
    };
    let worth = |leg: &Posting| values.of(leg.amount.abs(), &leg.asset, event.on);
    let given: Decimal = legs().filter(|leg| leg.amount < Decimal::ZERO).map(worth).sum();
    let got: BTreeSet<_> = legs()
        .filter(|leg| leg.amount > Decimal::ZERO)
        .map(|leg| &leg.asset)
        .collect();
    if got.len() == 1 {
        let all: Decimal = legs()
            .filter(|leg| leg.amount > Decimal::ZERO)
            .map(|leg| leg.amount)
            .sum();
        return (given * posting.amount / all, event.on);
    }
    // several things for one price: each takes the part its value has in the whole
    let all: Decimal = legs().filter(|leg| leg.amount > Decimal::ZERO).map(worth).sum();
    let part = crate::ratio(worth(posting), all).unwrap_or_default();
    (given * part, event.on)
}

fn take(lots: &mut VecDeque<Lot>, mut amount: Decimal) {
    while let Some(oldest) = lots.front_mut() {
        if oldest.amount > amount {
            oldest.paid -= oldest.paid * amount / oldest.amount;
            oldest.amount -= amount;
            return;
        }
        amount -= oldest.amount;
        lots.pop_front();
    }
}
