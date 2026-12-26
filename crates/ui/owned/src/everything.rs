/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:18.968863
+ Revised: 	2026/12/26 21:10:21.900998
*/

//! Every thing in a table, or in a list where there is no room for one.

use dioxus::prelude::*;
use trebris_figures::{Holding, Month, balances, ratio};
use trebris_ledger::{Asset, AssetId, AssetKind, BY_HAND, Decimal};
use trebris_ui_charts::spark;
use trebris_ui_shared::{App, Icon, Line, Nav, Panel, Screen, class_icon, to_float};

/// The months of the small lines.
const MONTHS: i32 = 24;

/// A thing as its line says it.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    asset: AssetId,
    icon: &'static str,
    name: String,
    sub: String,
    line: String,
    price: Option<String>,
    paid: String,
    worth: String,
    gain: String,
    tone: &'static str,
    part: String,
}

#[component]
pub(crate) fn Everything(held: ReadSignal<Vec<Holding>>, all: ReadSignal<Decimal>) -> Element {
    let app = App::get();
    let t = app.texts();
    let rows = use_memo(move || {
        let past = past(&app);
        held.read()
            .iter()
            .map(|held| told(&app, held, all(), &past))
            .collect::<Vec<_>>()
    });
    rsx! {
        section { class: "p dk w12",
            table {
                thead {
                    tr {
                        for name in [t.everything, t.last_2_years, t.price, t.paid, t.worth, t.gain, t.part_of_all] {
                            th { key: "{name}", {name} }
                        }
                    }
                }
                tbody {
                    for told in rows() {
                        Row { key: "{told.asset}", told }
                    }
                }
            }
        }
        Panel { span: 12, title: t.everything, class: "ph",
            for told in rows() {
                Short { key: "{told.asset}", told }
            }
        }
    }
}

#[component]
fn Row(told: Told) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let asset = told.asset.clone();
    rsx! {
        tr { class: "go", onclick: move |_| nav.go(Screen::Thing(told.asset.clone())),
            td {
                div { class: "n",
                    span { class: "ic", Icon { name: told.icon } }
                    button { r#type: "button", onclick: move |_| nav.go(Screen::Thing(asset.clone())),
                        b { {told.name} }
                        span { class: "mut sm", {told.sub} }
                    }
                }
            }
            td { svg { class: "spark", width: "94", height: "28", view_box: "0 0 94 28", "aria-hidden": "true", dangerous_inner_html: told.line } }
            td { if let Some(price) = told.price { {price} } else { span { class: "mut", {app.texts().by_hand} } } }
            td { {told.paid} }
            td { b { {told.worth} } }
            td { class: told.tone, {told.gain} }
            td { {told.part} }
        }
    }
}

#[component]
fn Short(told: Told) -> Element {
    let nav = Nav::get();
    rsx! {
        button { r#type: "button", class: "row", onclick: move |_| nav.go(Screen::Thing(told.asset.clone())),
            Line { icon: told.icon, name: told.name, sub: told.sub, value: told.worth, note: told.gain, tone: told.tone }
        }
    }
}

fn told(app: &App, held: &Holding, all: Decimal, past: &[Past]) -> Told {
    let (says, book) = (app.says(), app.book());
    let book = book.read();
    let asset = &book.assets()[&held.asset];
    let gain = ratio(held.worth - held.cost.paid, held.cost.paid);
    let is_one = matches!(asset.kind, AssetKind::Property(_) | AssetKind::Vehicle(_));
    let typed = book
        .prices()
        .values()
        .any(|price| price.asset == held.asset && price.source == BY_HAND);
    let values: Vec<f64> = past.iter().filter_map(|past| past.get(&held.asset).copied()).collect();
    Told {
        asset: held.asset.clone(),
        icon: class_icon(held.class),
        name: asset.name.clone(),
        sub: sub(app, held, asset),
        line: spark(&values),
        price: held.one.filter(|_| !(is_one && typed)).map(|one| says.price(one)),
        paid: says.whole(held.cost.paid),
        worth: says.whole(held.worth),
        gain: gain.map_or_else(|| "–".into(), |gain| says.change(gain)),
        tone: if held.worth >= held.cost.paid { "up" } else { "down" },
        part: ratio(held.worth, all).map(|part| says.part(part)).unwrap_or_default(),
    }
}

/// How many there are of what is counted, or since when it is held.
pub(crate) fn sub(app: &App, held: &Holding, asset: &Asset) -> String {
    let (t, says) = (app.texts(), app.says());
    let since = || {
        held.cost
            .since
            .map(|on| says.fill(t.since, &[&says.day(on)]))
            .unwrap_or_default()
    };
    match &asset.kind {
        AssetKind::Property(_) | AssetKind::Vehicle(_) => since(),
        AssetKind::MetalItem(piece) => {
            let (count, grams) = (says.marks.exact(held.amount, 8), says.marks.exact(piece.weight_g, 3));
            format!("{count} × {grams} g, {}", says.marks.exact(piece.purity, 4))
        }
        _ if held.amount == Decimal::ONE => since(),
        _ => format!(
            "{} × {}",
            says.marks.exact(held.amount, 8),
            held.one.map(|one| says.price(one)).unwrap_or_default()
        ),
    }
}

/// What each thing held was worth at one moment.
type Past = std::collections::BTreeMap<AssetId, f64>;

fn past(app: &App) -> Vec<Past> {
    let book = app.book();
    let book = book.read();
    let values = app.values(&book);
    let ends = Month::of(app.today())
        .back(MONTHS)
        .into_iter()
        .map(|month| month.last().min(app.today()));
    let at = |on| {
        let mut worth = Past::new();
        for ((_, asset), amount) in balances(&book, on) {
            let one = to_float(values.of(amount, &asset, on));
            *worth.entry(asset).or_default() += one;
        }
        worth
    };
    ends.map(at).collect()
}
