/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.476926
+ Revised: 	2026/12/26 19:35:42.476926
*/

//! Income and spending, one posting at a time, and what they add up to by category, tag and day.

use crate::Values;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use trebris_ledger::{AccountId, Book, CategoryId, Date, Decimal, EventId, FlowKind, Place, TagId};

/// Money that came in or was spent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    /// The event.
    pub event: EventId,
    /// Its day.
    pub on: Date,
    /// The account.
    pub account: AccountId,
    /// The category on top.
    pub top: CategoryId,
    /// The one under it, if it was sorted that far.
    pub under: Option<CategoryId>,
    /// Which way money of the category goes.
    pub kind: FlowKind,
    /// How much, above zero the way the category goes: a refund is spending below zero.
    pub amount: Decimal,
}

/// The income and spending of the days `days`, in order.
#[must_use]
pub fn flows(values: &Values, days: &RangeInclusive<Date>) -> Vec<Flow> {
    let book = values.book();
    let events = book.by_day();
    let sorted = events
        .into_iter()
        .filter(|event| days.contains(&event.on))
        .flat_map(|event| {
            event.postings.iter().filter_map(move |posting| {
                let (top, under, kind) = place(book, posting.category.as_ref()?)?;
                let worth = values.of(posting.amount, &posting.asset, event.on);
                Some(Flow {
                    event: event.id.clone(),
                    on: event.on,
                    account: posting.account.clone(),
                    top,
                    under,
                    kind,
                    amount: if kind == FlowKind::Spending { -worth } else { worth },
                })
            })
        });
    sorted.collect()
}

/// A category's place: the one on top, itself when it is under it, and the kind both have.
fn place(book: &Book, category: &CategoryId) -> Option<(CategoryId, Option<CategoryId>, FlowKind)> {
    match &book.categories().get(category)?.place {
        Place::Top(kind) => Some((category.clone(), None, *kind)),
        Place::Under(top) => match book.categories().get(top)?.place {
            Place::Top(kind) => Some((top.clone(), Some(category.clone()), kind)),
            Place::Under(_) => None,
        },
    }
}

/// Something and how much went on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Total<K> {
    /// What.
    pub of: K,
    /// How much.
    pub amount: Decimal,
}

/// Adds `flows` up by what `of` says, the largest first.
#[must_use]
pub fn totals<'a, K: Ord + Clone>(
    flows: impl IntoIterator<Item = &'a Flow>,
    of: impl Fn(&'a Flow) -> K,
) -> Vec<Total<K>> {
    let mut sums: BTreeMap<K, Decimal> = BTreeMap::new();
    for flow in flows {
        *sums.entry(of(flow)).or_default() += flow.amount;
    }
    let mut totals: Vec<_> = sums.into_iter().map(|(of, amount)| Total { of, amount }).collect();
    totals.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.of.cmp(&b.of)));
    totals
}

/// Spending by category on top, the largest first.
#[must_use]
pub fn by_category(flows: &[Flow]) -> Vec<Total<CategoryId>> {
    totals(flows.iter().filter(|flow| flow.kind == FlowKind::Spending), |flow| {
        flow.top.clone()
    })
}

/// What went on each part of the category `top`; `None` is what wasn't sorted further.
#[must_use]
pub fn inside(flows: &[Flow], top: &CategoryId) -> Vec<Total<Option<CategoryId>>> {
    totals(flows.iter().filter(|flow| flow.top == *top), |flow| flow.under.clone())
}

/// What was spent each day, in order.
#[must_use]
pub fn by_day(flows: &[Flow]) -> Vec<(Date, Decimal)> {
    let mut sums: BTreeMap<Date, Decimal> = BTreeMap::new();
    for flow in flows.iter().filter(|flow| flow.kind == FlowKind::Spending) {
        *sums.entry(flow.on).or_default() += flow.amount;
    }
    sums.into_iter().collect()
}

/// The income and spending that carries `tag`, whenever it was.
#[must_use]
pub fn of_tag(values: &Values, tag: &TagId) -> Vec<Flow> {
    let mut flows = flows(values, &(Date::MIN..=Date::MAX));
    let events = values.book().events();
    flows.retain(|flow| events.get(&flow.event).is_some_and(|event| event.tags.contains(tag)));
    flows
}
