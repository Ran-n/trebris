/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:06.035588
+ Revised: 	2026/12/26 21:10:17.039042
*/

//! How far a goal is.

use crate::{Month, Values, balances, flows, own_part, ratio, standings, usual};
use trebris_ledger::{Date, Decimal, Goal, GoalKind};

/// The part of a goal that is reached on `today`: 1 is all of it. Never below zero.
#[must_use]
pub fn reached(values: &Values, goal: &Goal, today: Date) -> Decimal {
    let so_far = match &goal.kind {
        GoalKind::Worth => standings(values, &[today]).first().map(crate::Standing::worth),
        GoalKind::Saved(account) => {
            let held = balances(values.book(), today);
            let inside = held.iter().filter(|((of, _), _)| of == account);
            Some(
                inside
                    .map(|((_, asset), amount)| values.of(*amount, asset, today))
                    .sum(),
            )
        }
        GoalKind::KeepMonthly => usual_month(values, today).map(crate::MonthFlow::kept),
        GoalKind::Runway => runway(values, today),
        GoalKind::Own(asset) => own_part(values, asset, today).map(|part| part * Decimal::ONE_HUNDRED),
    };
    let part = so_far.and_then(|so_far| ratio(so_far, goal.target));
    part.unwrap_or_default().max(Decimal::ZERO)
}

/// The months a person could live as usual on the money they have; `None` before anything was spent.
#[must_use]
pub fn runway(values: &Values, today: Date) -> Option<Decimal> {
    let money = standings(values, &[today])
        .first()?
        .classes
        .get(&crate::Class::Money)
        .copied();
    let spending = usual_month(values, today)?.spending;
    (spending > Decimal::ZERO).then(|| ratio(money.unwrap_or_default().max(Decimal::ZERO), spending))?
}

/// The usual month as far as is known: before a whole month has gone by, this one so far.
#[must_use]
pub fn usual_month(values: &Values, today: Date) -> Option<crate::MonthFlow> {
    let month = Month::of(today);
    let from = month.plus(-12).first();
    let flows = flows(values, &(from..=today));
    let so_far = || crate::month_flows(&flows, &[month]).first().copied();
    usual(&flows, month).or_else(|| so_far().filter(|flow| *flow != crate::MonthFlow::default()))
}
