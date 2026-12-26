/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.188673
+ Revised: 	2026/12/26 21:10:22.051304
*/

//! Everything owned, and each thing on its own.

mod everything;
mod home;
mod invested;
mod thing;

pub use thing::ThingScreen;

use dioxus::prelude::*;
use everything::Everything;
use invested::Invested;
use trebris_figures::{Class, Holding, Speed, Standing, holdings, ratio, standings};
use trebris_ledger::{AccountKind, Decimal};
use trebris_ui_shared::{Adding, App, Figure, Figures, Head, Icon, Meter, Nav, Panel, Sheet, to_float};

/// What is owned today.
#[derive(Clone, Debug, PartialEq)]
struct Owned {
    standing: Standing,
    held: Vec<Holding>,
}

impl Owned {
    fn of(app: &App) -> Self {
        let book = app.book();
        let book = book.read();
        let values = app.values(&book);
        Self {
            standing: standings(&values, &[app.today()]).remove(0),
            held: holdings(&values, app.today()),
        }
    }

    /// What the investments are worth, and what was paid for them.
    fn invested(&self) -> (Decimal, Decimal) {
        let investments = || self.held.iter().filter(|held| held.class.is_investment());
        (
            investments().map(|held| held.worth).sum(),
            investments().map(|held| held.cost.paid).sum(),
        )
    }
}

/// The screen of everything owned.
#[component]
pub fn OwnedScreen() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let owned = use_memo(move || Owned::of(&app));
    let has_investments = owned.read().held.iter().any(|held| held.class.is_investment());
    rsx! {
        Head { title: t.what_you_own }
        div { class: "g",
            Figures { figures: figures(&app, &owned.read()) }
            if has_investments {
                Invested {}
            }
            Panel { span: if has_investments { 4 } else { 12 }, title: t.how_fast,
                div { class: "meters",
                    for (name, value, part) in speeds(&app, &owned.read()) {
                        div { key: "{name}", Meter { name, value, part } }
                    }
                }
            }
            if owned.read().held.is_empty() {
                Panel { span: 12, title: t.everything,
                    p { class: "empty", {t.owned_empty} }
                    button { r#type: "button", class: "link", onclick: move |_| nav.open(Sheet::Add(Adding::Bought)), Icon { name: "plus" } {t.add} }
                }
            } else {
                Everything { held: owned.read().held.clone(), all: owned.read().standing.owned }
            }
        }
    }
}

fn figures(app: &App, owned: &Owned) -> Vec<Figure> {
    let (t, says) = (app.texts(), app.says());
    let book = app.book();
    let loans = book
        .read()
        .accounts()
        .values()
        .filter(|account| account.kind == AccountKind::Loan)
        .count();
    let loans = match loans {
        0 => t.no_loans.into(),
        1 => t.one_loan.into(),
        many => says.fill(t.loans, &[&many.to_string()]),
    };
    let (worth, paid) = owned.invested();
    let figure = |name: &str, value: Decimal, sub: String| Figure {
        name: name.into(),
        value: says.whole(value),
        sub,
        tone: "",
    };
    let gain = ratio(worth - paid, paid).map(|gain| Figure {
        tone: if worth >= paid { "up" } else { "down" },
        ..figure(t.investments, worth, says.fill(t.on_paid, &[&says.change(gain)]))
    });
    let always = [
        figure(t.everything_owned, owned.standing.owned, t.before_loans.into()),
        figure(t.you_owe, owned.standing.owed, loans),
    ];
    always.into_iter().chain(gain).collect()
}

/// How much could be used how soon.
fn speeds(app: &App, owned: &Owned) -> Vec<(String, String, f64)> {
    let (t, says) = (app.texts(), app.says());
    let names = [
        (Speed::Today, t.fast_today),
        (Speed::Days, t.fast_days),
        (Speed::Weeks, t.fast_weeks),
        (Speed::Months, t.fast_months),
    ];
    let of = |speed: Speed| -> Decimal {
        let classes = owned.standing.classes.iter();
        classes
            .filter(|(class, _): &(&Class, _)| class.speed() == speed)
            .map(|(_, worth)| *worth)
            .sum()
    };
    let all = owned.standing.worth();
    let meter = |(speed, name): (Speed, &str)| {
        let worth = of(speed);
        (
            name.to_owned(),
            says.whole(worth),
            to_float(ratio(worth, all).unwrap_or_default()),
        )
    };
    names.into_iter().map(meter).collect()
}
