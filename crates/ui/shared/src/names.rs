/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.706708
+ Revised: 	2026/12/26 21:10:22.397557
*/

//! What groups and reasons are called.

use crate::Says;
use trebris_figures::{Class, StepKind};
use trebris_i18n::Texts;
use trebris_ledger::{Book, Decimal, Goal, GoalKind};

/// A group's name.
#[must_use]
pub fn class_name(t: &Texts, class: Class) -> &'static str {
    match class {
        Class::Property => t.property,
        Class::Money => t.money,
        Class::Shares => t.shares,
        Class::Vehicles => t.vehicles,
        Class::Metals => t.metals,
        Class::Crypto => t.crypto,
        Class::Cards => t.cards,
        Class::Other => t.other,
    }
}

/// A group's icon.
#[must_use]
pub fn class_icon(class: Class) -> &'static str {
    match class {
        Class::Property => "home",
        Class::Money => "money",
        Class::Shares => "chart",
        Class::Vehicles => "car",
        Class::Metals => "bar",
        Class::Crypto => "coin",
        Class::Cards => "card",
        Class::Other => "bag",
    }
}

/// The name of a reason for a change of worth, short enough to stand under a bar.
#[must_use]
pub fn step_name(t: &Texts, kind: StepKind) -> &'static str {
    match kind {
        StepKind::Saved => t.step_saved,
        StepKind::LoanPaid => t.step_loan,
        StepKind::Property => t.step_property,
        StepKind::Markets => t.step_markets,
        StepKind::Vehicles => t.step_vehicles,
        StepKind::Other => t.step_other,
        StepKind::Written => t.step_written,
    }
}

/// What a goal is called: what it is about and how much, in the language of now and with the names of now.
#[must_use]
pub fn goal_name(says: &Says, book: &Book, goal: &Goal) -> String {
    let t = says.texts();
    let much = says.whole(goal.target);
    match &goal.kind {
        GoalKind::Worth => format!("{} {much}", t.goal_worth),
        GoalKind::KeepMonthly => format!("{}: {much}", t.goal_monthly),
        GoalKind::Runway => format!("{}: {}", t.goal_runway, says.marks.exact(goal.target, 1)),
        GoalKind::Saved(account) => {
            let account = book.accounts().get(account).map_or("", |account| &account.name);
            format!("{account}: {much}")
        }
        GoalKind::Own(asset) => {
            let asset = book.assets().get(asset).map_or("", |asset| &asset.name);
            format!("{asset}: {}", says.marks.percent(goal.target / Decimal::ONE_HUNDRED, 0))
        }
    }
}
