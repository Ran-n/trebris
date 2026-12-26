/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.354052
+ Revised: 	2026/12/26 21:10:14.876730
*/

//! What moved a person's worth from one day to another, in steps that add up exactly.

use crate::worth::class;
use crate::{Class, Standing, Values, flows, standings};
use std::collections::BTreeMap;
use trebris_ledger::{AccountKind, Date, Decimal, Event, EventKind, FlowKind};

/// A reason for a change of worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepKind {
    /// Kept from what came in, beyond what paid off loans.
    Saved,
    /// Loans paid off.
    LoanPaid,
    /// Homes worth more or less.
    Property,
    /// Shares, crypto, metals and cards worth more or less.
    Markets,
    /// Vehicles worth more or less.
    Vehicles,
    /// Other things and other currencies worth more or less.
    Other,
    /// Things and money written down for the first time, and balances set right.
    Written,
}

/// A step and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The reason.
    pub kind: StepKind,
    /// How much, below zero when worth went down.
    pub amount: Decimal,
}

/// What moved worth between the end of `from` and the end of `to`. Reasons that moved nothing are left out, and the
/// rest adds up to the whole difference.
#[must_use]
pub fn steps(values: &Values, from: Date, to: Date) -> Vec<Step> {
    let [before, after] = &standings(values, &[from, to])[..] else {
        return Vec::new();
    };
    let days = from.tomorrow().unwrap_or(to)..=to;
    let mut sums: BTreeMap<StepKind, Decimal> = BTreeMap::new();
    let kept: Decimal = flows(values, &days).iter().map(kept).sum();
    let mut put_in: BTreeMap<Class, Decimal> = BTreeMap::new();
    let (mut paid_off, mut written) = (Decimal::ZERO, Decimal::ZERO);
    for event in values.book().events().values().filter(|event| days.contains(&event.on)) {
        paid_off += loans_paid(values, event);
        written += written_down(values, event);
        for (class, amount) in moved_in(values, event) {
            *put_in.entry(class).or_default() += amount;
        }
    }
    for (kind, grew) in grown(before, after, &put_in) {
        *sums.entry(kind).or_default() += grew;
    }
    sums.insert(StepKind::Saved, kept - paid_off);
    sums.insert(StepKind::LoanPaid, paid_off);
    sums.insert(StepKind::Written, written);
    let explained: Decimal = sums.values().sum();
    sums.insert(StepKind::Other, after.worth() - before.worth() - explained);
    let steps = sums.into_iter().map(|(kind, amount)| Step {
        kind,
        amount: amount.round_dp(2),
    });
    steps.filter(|step| !step.amount.is_zero()).collect()
}

/// How much each group's own value moved, beyond what was put in or taken out.
fn grown<'a>(
    before: &'a Standing,
    after: &'a Standing,
    put_in: &'a BTreeMap<Class, Decimal>,
) -> impl Iterator<Item = (StepKind, Decimal)> + 'a {
    let groups = [
        (Class::Property, StepKind::Property),
        (Class::Shares, StepKind::Markets),
        (Class::Crypto, StepKind::Markets),
        (Class::Metals, StepKind::Markets),
        (Class::Cards, StepKind::Markets),
        (Class::Vehicles, StepKind::Vehicles),
    ];
    let of = |sums: &BTreeMap<Class, Decimal>, class| sums.get(&class).copied().unwrap_or_default();
    groups.into_iter().map(move |(class, kind)| {
        (
            kind,
            of(&after.classes, class) - of(&before.classes, class) - of(put_in, class),
        )
    })
}

fn kept(flow: &crate::Flow) -> Decimal {
    match flow.kind {
        FlowKind::Income => flow.amount,
        FlowKind::Spending => -flow.amount,
    }
}

/// What a payment took off loans. Borrowing isn't a step: what it bought came in as it went out.
fn loans_paid(values: &Values, event: &Event) -> Decimal {
    let is_move = |posting: &&trebris_ledger::Posting| {
        let account = values.book().accounts().get(&posting.account);
        let is_loan = account.is_some_and(|account| account.kind == AccountKind::Loan);
        is_loan && event.kind == EventKind::Happened && posting.exchange.is_none() && posting.category.is_none()
    };
    let worth = |posting: &trebris_ledger::Posting| values.of(posting.amount, &posting.asset, event.on);
    event.postings.iter().filter(is_move).map(worth).sum()
}

/// What was only written down after the end of `from` and up to `to`: what was there already, and balances set right.
#[must_use]
pub fn written_since(values: &Values, from: Date, to: Date) -> Decimal {
    let events = values.book().events().values();
    let events = events.filter(|event| event.on > from && event.on <= to);
    events.map(|event| written_down(values, event)).sum()
}

fn written_down(values: &Values, event: &Event) -> Decimal {
    if event.kind == EventKind::Happened {
        return Decimal::ZERO;
    }
    event
        .postings
        .iter()
        .map(|posting| values.of(posting.amount, &posting.asset, event.on))
        .sum()
}

/// What an event put into each group, as `standings` counts them: a loan counts in the group of what it pays for.
fn moved_in(values: &Values, event: &Event) -> Vec<(Class, Decimal)> {
    let book = values.book();
    let class_of = |posting: &trebris_ledger::Posting| {
        let loan = book
            .accounts()
            .get(&posting.account)
            .and_then(|account| account.loan.as_ref());
        let paid_for = loan.and_then(|loan| loan.pays_for.first());
        class(book, paid_for.unwrap_or(&posting.asset)).unwrap_or(Class::Other)
    };
    let worth = |posting: &trebris_ledger::Posting| values.of(posting.amount, &posting.asset, event.on);
    event
        .postings
        .iter()
        .map(|posting| (class_of(posting), worth(posting)))
        .collect()
}
