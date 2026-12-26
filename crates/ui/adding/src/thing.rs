/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.588347
+ Revised: 	2026/12/26 21:10:18.719856
*/

//! Something bought, or that was already there.

mod fields;
mod make;

use crate::money::Amount;
use dioxus::prelude::*;
use fields::{Kind, Metal, What};
use trebris_ledger::{AccountId, Date, Decimal};
use trebris_ui_shared::{AccountPick, App, DateField, Failed, Nav, Typed, use_typed};

/// What is being filled in.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Thing {
    pub kind: Signal<Kind>,
    /// More of something there is; none for something new.
    pub known: Signal<String>,
    pub name: Typed,
    pub count: Typed,
    pub cost: Typed,
    pub worth: Typed,
    pub had_it: Signal<bool>,
    pub account: Signal<Option<AccountId>>,
    pub on: Signal<Date>,
    pub metal: Signal<Metal>,
    pub weight: Typed,
    pub purity: Typed,
    pub is_certified: Signal<bool>,
    pub gram: Typed,
}

/// The fields of a thing, and the button that saves them.
#[component]
pub(crate) fn Bought() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let first = app.money_accounts().first().map(|account| account.id.clone());
    let mut thing = Thing {
        kind: use_signal(|| Kind::Share),
        known: use_signal(String::new),
        name: use_typed(String::new),
        count: use_typed(|| "1".into()),
        cost: use_typed(String::new),
        worth: use_typed(String::new),
        had_it: use_signal(|| false),
        account: use_signal(|| first),
        on: use_signal(|| app.today()),
        metal: use_signal(|| Metal::Gold),
        weight: use_typed(String::new),
        purity: use_typed(|| app.marks().exact(Decimal::new(999, 3), 4)),
        is_certified: use_signal(|| true),
        gram: use_typed(String::new),
    };
    let mut why = use_signal(String::new);
    let save = move |_| match make::save(&app, thing) {
        Ok((said, back)) => {
            nav.say_undo(said, Some(back));
            let mut open = nav.sheet;
            open.set(None);
        }
        Err(said) => why.set(said),
    };
    rsx! {
        div { class: "db",
            What { thing }
            div { class: "lb", {t.whole_price} }
            Amount { typed: thing.cost }
            label { class: "check",
                input { r#type: "checkbox", checked: (thing.had_it)(), onchange: move |event| thing.had_it.set(event.checked()) }
                {t.had_it}
            }
            if !(thing.had_it)() {
                div { class: "lb", {t.paid_from} }
                AccountPick { label: t.paid_from, value: (thing.account)(), on_choose: move |id| thing.account.set(Some(id)) }
            }
            div { class: "two2", DateField { label: t.when, value: (thing.on)(), on_choose: move |day| thing.on.set(day) } }
        }
        div { class: "df",
            Failed { why: why() }
            div { class: "buttons", button { r#type: "button", class: "btn", onclick: save, {t.save} } }
        }
    }
}
