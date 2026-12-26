/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.265472
+ Revised: 	2026/12/26 21:10:22.100580
*/

//! One thing: what it is worth, what it cost, and what can be done with it.

use crate::everything::sub;
use crate::home::{Debt, Home};
use dioxus::prelude::*;
use trebris_figures::{Holding, held, holdings, points, ratio};
use trebris_ledger::{Asset, AssetId, AssetKind, Decimal};
use trebris_records::{movements_of, read};
use trebris_ui_charts::{Chart, Line, Lines, Size, lines};
use trebris_ui_shared::{App, Ask, Figure, Figures, Head, Icon, Movements, Nav, Panel, Screen, to_decimal, to_float};

/// The screen of one thing. When it is gone, everything owned is shown instead.
#[component]
pub fn ThingScreen(asset: ReadSignal<AssetId>) -> Element {
    let app = App::get();
    let t = app.texts();
    let found = use_memo(move || {
        let book = app.book();
        let book = book.read();
        let row = book.assets().get(&*asset.read())?.clone();
        let held = holdings(&app.values(&book), app.today())
            .into_iter()
            .find(|held| held.asset == row.id);
        Some((row, held))
    });
    let Some((row, held)) = found() else {
        return rsx! { crate::OwnedScreen {} };
    };
    let debt = use_memo(move || Debt::of(&app, &asset.read()));
    let movements = {
        let book = app.book();
        let book = book.read();
        let values = app.values(&book);
        let of = movements_of(&book, &row.id).into_iter().rev();
        of.filter_map(|event| read(&values, event)).collect::<Vec<_>>()
    };
    rsx! {
        Head { title: row.name.clone(), back: Screen::Owned }
        div { class: "g",
            if let (Some(held), None) = (&held, debt()) {
                Figures { figures: figures(&app, held, &row) }
            }
            if let Some(debt) = debt() {
                Home { asset: row.id.clone(), debt }
            } else {
                Panel { span: 8, title: t.value_over_time,
                    Chart { height: 236.0, label: t.value_over_time, draw: move |size| value_line(&app, &asset.read(), size) }
                }
            }
            Doing { row: row.clone(), is_held: held.is_some(), owes: debt.read().is_some() }
            Panel { span: 12, title: t.history, Movements { movements, days: true } }
        }
    }
}

fn figures(app: &App, held: &Holding, row: &Asset) -> Vec<Figure> {
    let (t, says) = (app.texts(), app.says());
    let gain = held.worth - held.cost.paid;
    let tone = if gain < Decimal::ZERO { "down" } else { "up" };
    let change = ratio(gain, held.cost.paid)
        .map(|change| says.change(change))
        .unwrap_or_default();
    let since = held
        .cost
        .since
        .map(|on| says.fill(t.since, &[&says.day(on)]))
        .unwrap_or_default();
    let figure = |name: &str, value: String, sub: String| Figure {
        name: name.into(),
        value,
        sub,
        tone: "",
    };
    vec![
        figure(t.worth, says.whole(held.worth), sub(app, held, row)),
        figure(t.paid, says.whole(held.cost.paid), since),
        Figure {
            tone,
            ..figure(t.gain, says.signed(gain), change)
        },
    ]
}

fn value_line(app: &App, asset: &AssetId, size: Size) -> String {
    let (says, today, book) = (app.says(), app.today(), app.book());
    let book = book.read();
    let values = app.values(&book);
    let first = movements_of(&book, asset).first().map_or(today, |event| event.on);
    let days = points(first, today);
    let worth = |on: &trebris_ledger::Date| {
        let amount = held(&book, asset, *on);
        to_float(values.of(amount, asset, *on))
    };
    let line = Line {
        name: String::new(),
        values: days.iter().map(worth).collect(),
        ink: "var(--mine)",
        shaded: true,
    };
    let labels = says.times(&days, today);
    lines(
        size,
        &Lines::new(
            &[line],
            &labels,
            (&|value| says.short(value), &|value| says.cents(to_decimal(value))),
        ),
    )
}

/// What can be done with a thing.
#[component]
fn Doing(row: Asset, is_held: ReadSignal<bool>, owes: ReadSignal<bool>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let can_owe = matches!(row.kind, AssetKind::Property(_) | AssetKind::Vehicle(_));
    let mut doing = Vec::new();
    if is_held() {
        doing.push((Ask::Price(row.id.clone()), "pen", t.set_price));
        doing.push((Ask::Sell(row.id.clone()), "up", t.sell));
    }
    if can_owe && !owes() && is_held() {
        doing.push((Ask::Loan(row.id.clone()), "bank", t.add_loan));
    }
    if !owes() {
        doing.push((Ask::Delete(row.id.clone()), "trash", t.delete_thing));
    }
    rsx! {
        Panel { span: if owes() { 12 } else { 4 }, class: "doing",
            for (ask, icon, name) in doing {
                button { key: "{name}", r#type: "button", class: "row", onclick: move |_| nav.ask(ask.clone()),
                    span { class: "ic", Icon { name: icon } }
                    b { {name} }
                }
            }
        }
    }
}
