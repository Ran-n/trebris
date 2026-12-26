/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.074655
+ Revised: 	2026/12/26 21:10:19.049031
*/

//! How worth changed each month, a row a year, the deeper the colour the larger the change.

use dioxus::prelude::*;
use trebris_figures::{Month, beginning, ratio, standings, written_since};
use trebris_ledger::{Date, Decimal};
use trebris_ui_charts::escape;
use trebris_ui_shared::{App, Legend, Panel};

const YEARS: i16 = 6;
/// A change this large, in thousandths, takes the next shade.
const SHADE: i64 = 6;

/// A month's change: in money, and as a part of what there was.
#[derive(Clone, Debug, PartialEq)]
struct Cell {
    title: String,
    change: Option<(Decimal, Decimal)>,
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    year: i16,
    months: Vec<Cell>,
    all: Option<Decimal>,
}

fn rows(app: &App) -> Vec<Row> {
    let (book, today, says) = (app.book(), app.today(), app.says());
    let book = book.read();
    let begins = beginning(&book).unwrap_or(today);
    let first = begins.year().max(today.year() - YEARS + 1);
    let ends_of = |year: i16| (1..=12).map(move |month| Month { year, month }.last());
    let days: Vec<Date> = (first..=today.year()).flat_map(ends_of).collect();
    let before = Date::constant(first - 1, 12, 31);
    // each month's change is between two of these
    let ends = [&[before], &days[..]].concat();
    let values = app.values(&book);
    let worth: Vec<Decimal> = standings(&values, &ends)
        .iter()
        .map(trebris_figures::Standing::worth)
        .collect();
    let known = |on: Date| on >= begins && Month::of(on) <= Month::of(today);
    let change = |at: usize| {
        // what was only written down isn't growth
        let was_there = ends[at] >= begins;
        let written = written_since(&values, ends[at], days[at]);
        let base = worth[at] + written;
        let change = worth[at + 1] - base;
        (was_there && known(days[at])).then(|| Some((change, ratio(change, base)?)))?
    };
    let row = |(row, months): (usize, &[Date])| {
        let cell = |(at, on): (usize, &Date)| Cell {
            title: says.month_year(Month::of(*on)),
            change: change(row * 12 + at),
        };
        let months: Vec<_> = months.iter().enumerate().map(cell).collect();
        let sum: Decimal = months
            .iter()
            .filter_map(|cell| cell.change)
            .map(|(change, _)| change)
            .sum();
        let start = months.iter().position(|cell| cell.change.is_some());
        Row {
            year: days[row * 12].year(),
            all: start.and_then(|start| ratio(sum, worth[row * 12 + start])),
            months,
        }
    };
    days.chunks(12).enumerate().map(row).rev().collect()
}

#[component]
pub(crate) fn Heat() -> Element {
    let app = App::get();
    let (t, says) = (app.texts(), app.says());
    let rows = use_memo(move || rows(&app));
    let is_empty = rows.read().iter().all(|row| row.all.is_none());
    let names: Vec<_> = (1..=12)
        .map(|month| says.month_short(Month { year: 2026, month }))
        .collect();
    rsx! {
        Panel { span: 7, title: t.change_by_month, sub: t.in_percent,
            if is_empty {
                p { class: "empty", {t.too_early} }
            } else {
                div { class: "hm",
                    span { class: "h" }
                    for name in names {
                        span { key: "{name}", class: "h", {name} }
                    }
                    span { class: "h", {t.year} }
                    for row in rows() {
                        Fragment { key: "{row.year}",
                            span { class: "h y", "{row.year}" }
                            for cell in row.months {
                                Shade { key: "{cell.title}", cell }
                            }
                            span { class: "all", {row.all.map(|all| says.change(all)).unwrap_or_default()} }
                        }
                    }
                }
                Legend { inks: vec![("var(--h3)", t.grew), ("var(--c3)", t.shrank)] }
            }
        }
    }
}

#[component]
fn Shade(cell: Cell) -> Element {
    let says = App::get().says();
    let Some((change, part)) = cell.change else {
        return rsx! { span {} };
    };
    let shade = (part.abs() * Decimal::from(1000) / Decimal::from(SHADE))
        .ceil()
        .min(Decimal::from(3));
    let is_flat = part.abs() < Decimal::new(5, 4);
    let ink = if part > Decimal::ZERO { "h" } else { "c" };
    let class = if is_flat {
        "flat".to_owned()
    } else {
        format!("{ink}{shade}")
    };
    let tip = format!("<b>{}</b><br>{}", escape(&cell.title), escape(&says.signed(change)));
    rsx! {
        span { class: "{class}", tabindex: 0, "data-tip": tip, {says.marks.number(part * Decimal::ONE_HUNDRED, 1)} }
    }
}
