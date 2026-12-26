/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.249783
+ Revised: 	2026/12/26 21:10:22.802566
*/

//! Lines of a list, and the one that says a movement.

use crate::{App, Icon, MoneyPart, Nav, Screen, Sheet};
use dioxus::prelude::*;
use trebris_ledger::{Book, Date, TagId};
use trebris_records::{Movement, Sort};

/// A line: an icon, a name with something under it, and a figure with something under it.
#[component]
pub fn Line(
    #[props(default, into)] icon: String,
    #[props(into)] name: String,
    #[props(default, into)] sub: String,
    #[props(default, into)] value: String,
    #[props(default, into)] note: String,
    #[props(default)] tone: &'static str,
) -> Element {
    rsx! {
        if !icon.is_empty() {
            span { class: "ic", Icon { name: icon } }
        }
        span { class: "t",
            b { {name} }
            if !sub.is_empty() {
                span { class: "mut sm", {sub} }
            }
        }
        span { class: "v",
            b { {value} }
            if !note.is_empty() {
                span { class: if tone.is_empty() { "sm mut" } else { "sm {tone}" }, {note} }
            }
        }
    }
}

/// What a movement says.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    icon: String,
    name: String,
    sub: String,
    account: String,
    tags: Vec<(TagId, String)>,
    amount: String,
    is_income: bool,
}

fn told(app: &App, book: &Book, movement: &Movement) -> Told {
    let says = app.says();
    let own = book
        .accounts()
        .get(&movement.account)
        .map(|account| account.name.clone());
    let own = own.unwrap_or_default();
    let (icon, name, sub) = named(app, book, movement, &own);
    let tag = |id: &TagId| Some((id.clone(), book.tags().get(id)?.name.clone()));
    let is_plain = matches!(movement.sort, Sort::Moved(_));
    Told {
        icon,
        name: if movement.title.is_empty() {
            name
        } else {
            movement.title.clone()
        },
        sub,
        account: if is_plain { String::new() } else { own },
        tags: movement.tags.iter().filter_map(tag).collect(),
        amount: if is_plain {
            says.cents(movement.amount)
        } else {
            says.signed_cents(movement.amount)
        },
        is_income: matches!(movement.sort, Sort::Received(_)),
    }
}

/// A movement's icon, its name when the person gave it none, and what goes under it.
fn named(app: &App, book: &Book, movement: &Movement, own: &str) -> (String, String, String) {
    let t = app.texts();
    let account = |id| {
        book.accounts()
            .get(id)
            .map(|account| account.name.clone())
            .unwrap_or_default()
    };
    let asset = |id| {
        book.assets()
            .get(id)
            .map(|asset| asset.name.clone())
            .unwrap_or_default()
    };
    let (icon, name, sub) = match &movement.sort {
        Sort::Spent(category) | Sort::Received(category) => {
            let (icon, top, part) = app.category(category);
            if part.is_empty() {
                return (icon, top, String::new());
            }
            return (icon, part, top);
        }
        Sort::Moved(to) => (
            "swap",
            t.tab_moved.into(),
            app.says().fill(t.moved_to, &[own, &account(to)]),
        ),
        Sort::Opening(Some(thing)) => ("own", asset(thing), t.opening_balance.into()),
        Sort::Opening(None) => ("own", t.opening_balance.into(), own.into()),
        Sort::Corrected => ("pen", t.corrected.into(), own.into()),
        Sort::Bought(thing) => ("chart", asset(thing), t.tab_bought.into()),
        Sort::Sold(thing) => ("chart", asset(thing), t.sold.into()),
        Sort::LoanPaid(loan) => ("home", t.loan_payment.into(), account(loan)),
    };
    (icon.into(), name, sub)
}

/// A movement, with its day when it is `dated`. A press opens it.
#[component]
pub fn MovementLine(movement: Movement, #[props(default)] dated: bool, hidden: Option<TagId>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let told = told(&app, &app.book().read(), &movement);
    let event = movement.event.clone();
    let day = dated.then(|| app.says().short_day(movement.on, app.today()));
    let sub: Vec<_> = day
        .into_iter()
        .chain([told.sub])
        .filter(|part| !part.is_empty())
        .collect();
    rsx! {
        div { class: "row",
            span { class: "ic", Icon { name: told.icon } }
            button { r#type: "button", class: "t", onclick: move |_| nav.open(Sheet::Change(event.clone())),
                b { {told.name} }
                span { class: "mut sm", {sub.join(", ")} }
            }
            span { class: "tgs",
                for (id, name) in told.tags.into_iter().filter(|(id, _)| hidden.as_ref() != Some(id)) {
                    button { key: "{id}", r#type: "button", class: "tg", onclick: move |_| nav.go(Screen::Money(MoneyPart::Tags(Some(id.clone())))), {name} }
                }
            }
            span { class: "mut sm dk ac", {told.account} }
            span { class: "v", b { class: if told.is_income { "up" }, {told.amount} } }
        }
    }
}

/// Movements under the day they happened, or one after another without `days`.
#[component]
pub fn Movements(movements: Vec<Movement>, #[props(default)] days: bool, hidden: Option<TagId>) -> Element {
    let app = App::get();
    let (today, says) = (app.today(), app.says());
    if movements.is_empty() {
        return rsx! { p { class: "empty", {app.texts().nothing_yet} } };
    }
    let mut last: Option<Date> = None;
    let mut lines = Vec::with_capacity(movements.len());
    for movement in movements {
        let heading = (days && last != Some(movement.on)).then(|| says.heading(movement.on, today));
        last = Some(movement.on);
        lines.push((heading, movement));
    }
    rsx! {
        div { class: "list",
            for (heading, movement) in lines {
                Fragment { key: "{movement.event}",
                    if let Some(heading) = heading {
                        div { class: "day", {heading} }
                    }
                    MovementLine { movement, dated: !days, hidden: hidden.clone() }
                }
            }
        }
    }
}
